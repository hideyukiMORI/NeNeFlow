use super::{Connection, Element, ReferenceIndex, StartTag, XmlFailure, XmlRejection, attribute};
use alloc::{collections::BTreeMap, sync::Arc, vec::Vec};
use flow_domain::{ElementId, FlowNode, NodeKind};
use xml::common::TextPosition;

mod process_start;
use process_start::ProcessStart;

/// 宣言順の範囲で所有プロセスを決める。参加者は前方参照できる。
pub(super) struct Scopes {
    pub(super) review: Option<flow_domain::CollaborationScope>,
    pub(super) execution: BTreeMap<ElementId, flow_domain::ExecutionFlag>,
    starts: Vec<ProcessStart>,
    parties: Vec<(FlowNode, Option<ElementId>)>,
    plane: Option<ElementId>,
    diagrams: usize,
    planes: usize,
    collaborations: usize,
    position: usize,
}

impl Scopes {
    pub(super) fn new() -> Self {
        Self {
            review: None,
            execution: BTreeMap::new(),
            starts: Vec::new(),
            parties: Vec::new(),
            plane: None,
            diagrams: 0,
            planes: 0,
            collaborations: 0,
            position: 0,
        }
    }
    pub(super) fn current(&self) -> Option<Arc<ElementId>> {
        self.starts.last()?.id.clone()
    }
    pub(super) fn ordinal(&self) -> usize {
        self.starts.len()
    }
    pub(super) fn multiple(&self) -> bool {
        self.starts.len() > 1
    }
    pub(super) fn record(&mut self, tag: &StartTag<'_>) {
        match (
            tag.name.namespace.as_deref(),
            tag.name.local_name.as_str(),
            tag.depth,
        ) {
            (Some(super::MODEL), "collaboration", 2) => {
                self.collaborations += 1;
                self.position = self.starts.len();
            }
            (Some(crate::xml_boundary::BPMNDI), "BPMNDiagram", 2) => self.diagrams += 1,
            (Some(crate::xml_boundary::BPMNDI), "BPMNPlane", 3) => {
                self.planes += 1;
                self.plane =
                    attribute(tag.attrs, "bpmnElement").and_then(|s| ElementId::parse(s).ok());
            }
            _ => {}
        }
    }

    fn owners(
        &self,
        ids: &[ElementId],
    ) -> Result<BTreeMap<ElementId, Arc<ElementId>>, XmlRejection> {
        let mut map = BTreeMap::new();
        for (index, start) in self.starts.iter().enumerate() {
            let owner = start.id.as_ref().ok_or(XmlRejection::ProcessCount)?;
            let end = self
                .starts
                .get(index + 1)
                .map_or(ids.len(), |next| next.index);
            for id in &ids[start.index..end] {
                map.insert(id.clone(), owner.clone());
            }
        }
        Ok(map)
    }
    pub(super) fn own_plane(
        &self,
        process: Option<&ElementId>,
        collaboration: Option<&ElementId>,
    ) -> bool {
        if self.collaborations != 0 {
            return process.is_some()
                && self.single_plane(collaboration)
                && matches!(self.parties.as_slice(), [(_, owner)] if owner.as_ref() == process);
        }
        self.diagrams == 1
            && self.planes == 1
            && process.is_some()
            && self.plane.as_ref() == process
    }
    fn single_plane(&self, collaboration: Option<&ElementId>) -> bool {
        self.diagrams == 1
            && self.planes == 1
            && self.collaborations == 1
            && collaboration.is_some()
            && self.plane.as_ref() == collaboration
            && !self.parties.is_empty()
    }
}

impl ReferenceIndex {
    pub(super) fn begin_process(
        &mut self,
        tag: &StartTag<'_>,
        id: Option<ElementId>,
    ) -> Result<(), XmlRejection> {
        if tag.depth != 2 {
            return Err(XmlRejection::ProcessCount);
        }
        let execution = attribute(tag.attrs, "isExecutable");
        self.scopes.starts.push(ProcessStart {
            explicit_execution: execution.is_some(),
            index: self.declaration_order.len(),
            id: id.clone().map(Arc::new),
            name: attribute(tag.attrs, "name").map(Into::into),
        });
        self.seen = true;
        self.process = Some(tag.depth);
        if let Some(key) = &id {
            self.owners.insert(tag.depth, key.clone());
            let flag = match execution {
                Some("true") => Some(flow_domain::ExecutionFlag::Enabled),
                None | Some("false") => None,
                Some(_) => Some(flow_domain::ExecutionFlag::Invalid),
            };
            if let Some(value) = flag {
                self.scopes.execution.insert(key.clone(), value);
            }
        }
        self.process_id = id;
        Ok(())
    }

    pub(super) fn internal_pool(&mut self, tag: &StartTag<'_>, id: ElementId) {
        let process = attribute(tag.attrs, "processRef").and_then(|s| ElementId::parse(s).ok());
        let name = attribute(tag.attrs, "name").map(Into::into);
        self.scopes
            .parties
            .push((FlowNode::new(id, NodeKind::Pool, name), process));
    }

    fn check_nested(&self) -> Result<(), XmlFailure> {
        if !self
            .nodes
            .iter()
            .any(|n| n.kind() == NodeKind::SubProcess && n.parent().is_some())
        {
            return Ok(());
        }
        let parents: BTreeMap<_, _> = self
            .nodes
            .iter()
            .filter_map(|n| Some((n.id(), n.parent()?)))
            .collect();
        for f in self.pending.iter().filter(|f| !f.message) {
            if parents.get(&f.source).copied() != f.parent.as_ref() {
                return Err(XmlFailure::at(XmlRejection::InvalidSource, f.position));
            }
            if parents.get(&f.target).copied() != f.parent.as_ref() {
                return Err(XmlFailure::at(XmlRejection::InvalidTarget, f.position));
            }
        }
        Ok(())
    }

    pub(super) fn resolve_scopes(&mut self, position: TextPosition) -> Result<(), XmlFailure> {
        let fail = |reason| XmlFailure::at(reason, position);
        if !self.seen {
            return Err(fail(XmlRejection::ProcessCount));
        }
        self.check_nested()?;
        if !self.scopes.multiple() {
            self.process_name = self
                .scopes
                .starts
                .first_mut()
                .and_then(|entry| entry.name.take());
            self.lanes.clear_scope();
            if self.scopes.parties.len() > 1 {
                return Err(fail(XmlRejection::ProcessCount));
            }
            if let Some((n, _)) = self.scopes.parties.pop() {
                self.local = Some(n.id().clone());
                self.local_name = n.name().map(Into::into);
            }
            return Ok(());
        }
        if !self
            .scopes
            .single_plane(self.collaboration.as_ref().map(|c| &c.0))
        {
            return Err(fail(XmlRejection::ProcessCount));
        }
        let mut owners = self.scopes.owners(&self.declaration_order).map_err(fail)?;
        self.attach_parties(&mut owners).map_err(fail)?;
        for node in &mut self.nodes {
            let owner = owners.get(node.id());
            if let Some(a) = node.attachment()
                && owner != owners.get(&a.activity)
            {
                return Err(fail(XmlRejection::InvalidTarget));
            }
            node.set_process_scope(owner.cloned());
        }
        for flow in &self.pending {
            check_scope(flow, &owners)?;
        }
        self.scopes.review = Some(self.review_scope(owners).map_err(fail)?);
        self.process_id = None;
        self.process_name = None;
        Ok(())
    }

    fn review_scope(
        &mut self,
        mut owners: BTreeMap<ElementId, Arc<ElementId>>,
    ) -> Result<flow_domain::CollaborationScope, XmlRejection> {
        use super::artifact::Pending;
        let id = self
            .scopes
            .plane
            .clone()
            .ok_or(XmlRejection::ProcessCount)?;
        let shared = Arc::new(id.clone());
        let processes = self.scopes.starts.iter_mut().filter_map(|entry| {
            Some((
                entry.id.as_deref()?.clone(),
                entry.name.take(),
                entry.explicit_execution,
            ))
        });
        for pool in self.nodes.iter().filter(|n| n.kind() == NodeKind::Pool) {
            owners
                .entry(pool.id().clone())
                .or_insert_with(|| shared.clone());
        }
        for message in self.pending.iter().filter(|f| f.message) {
            owners.insert(message.id.clone(), shared.clone());
        }
        for item in &self.artifacts {
            let (key, scope) = match item {
                Pending::Group(..) => continue,
                Pending::Association(link) => (&link.id, &link.scope),
                Pending::Annotation(key, .., scope) => (key, scope),
            };
            let process = scope.process.clone().ok_or(XmlRejection::ProcessCount)?;
            owners.insert(key.clone(), process);
        }
        Ok(flow_domain::CollaborationScope::new(
            id,
            processes,
            owners,
            self.scopes.position,
        ))
    }

    fn attach_parties(
        &mut self,
        owners: &mut BTreeMap<ElementId, Arc<ElementId>>,
    ) -> Result<(), XmlRejection> {
        let mut available: BTreeMap<_, _> = self
            .scopes
            .starts
            .iter()
            .filter_map(|entry| entry.id.as_ref().map(|v| (v.as_ref(), v.clone())))
            .collect();
        let mut nodes = Vec::new();
        for (pool, reference) in self.scopes.parties.drain(..) {
            let process = reference
                .and_then(|id| available.remove(&id))
                .ok_or(XmlRejection::InvalidTarget)?;
            owners.insert(pool.id().clone(), process);
            self.ids
                .insert(pool.id().clone(), Element::Node(NodeKind::Pool));
            nodes.push(pool);
        }
        nodes.append(&mut self.nodes);
        self.nodes = nodes;
        Ok(())
    }
}

fn check_scope(
    flow: &Connection,
    owners: &BTreeMap<ElementId, Arc<ElementId>>,
) -> Result<(), XmlFailure> {
    let from = owners.get(&flow.source);
    let to = owners.get(&flow.target);
    if flow.message {
        if from.is_some() && from == to {
            return Err(XmlFailure::at(XmlRejection::InvalidTarget, flow.position));
        }
    } else {
        let owner = owners.get(&flow.id);
        if owner.is_none() || from != owner {
            return Err(XmlFailure::at(XmlRejection::InvalidSource, flow.position));
        }
        if to != owner {
            return Err(XmlFailure::at(XmlRejection::InvalidTarget, flow.position));
        }
    }
    Ok(())
}
