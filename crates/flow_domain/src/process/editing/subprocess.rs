use super::{Process, Reject};
use crate::{ElementId, FlowNode, NodeKind, SequenceFlow};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

impl Process {
    pub fn scoped_node(&self, node: FlowNode) -> Result<FlowNode, Reject> {
        let b = node.bounds().ok_or(Reject::MissingBounds)?;
        let parent = self.scope_at(&node, b)?;
        if node.kind().is_start()
            && let Some(id) = parent
            && (node.kind() == NodeKind::MessageStart || self.node(id)?.event_subprocess())
        {
            return Err(Reject::InvalidTarget);
        }
        Ok(node.with_parent(parent.cloned()))
    }

    pub(super) fn scope_at(
        &self,
        node: &FlowNode,
        b: &crate::Bounds,
    ) -> Result<Option<&ElementId>, Reject> {
        if matches!(node.kind(), NodeKind::SubProcess | NodeKind::Pool)
            && self
                .data_shapes()
                .filter_map(crate::DataItem::bounds)
                .any(|area| area.overlaps(b))
        {
            return Err(Reject::InvalidTarget);
        }
        let mut parent = None;
        for n in self.nodes().iter().filter(|n| {
            n.id() != node.id()
                && !n.attached_to(node.id())
                && n.parent().is_none()
                && (n.kind() == NodeKind::SubProcess || node.kind() == NodeKind::SubProcess)
        }) {
            let Some(a) = n.bounds() else { continue };
            if !a.overlaps(b) {
                continue;
            }
            if parent.is_some()
                || n.collapsed()
                || !n.contains_child(b)
                || matches!(node.kind(), NodeKind::Pool | NodeKind::SubProcess)
            {
                return Err(Reject::InvalidTarget);
            }
            parent = Some(n.id());
        }
        Ok(parent)
    }
    pub fn toggled(&self, id: &ElementId) -> Result<Self, Reject> {
        if self.subplane() == Some(id) {
            return Err(Reject::InvalidTarget);
        }
        let mut next = self.clone();
        let n = Arc::make_mut(&mut next.nodes)
            .iter_mut()
            .find(|n| n.id() == id && n.kind() == NodeKind::SubProcess)
            .ok_or(Reject::UnknownNode)?;
        *n = n.clone().with_collapsed(!n.collapsed());
        Ok(next)
    }
    fn collapsed_ids(&self) -> BTreeSet<&ElementId> {
        let mut hidden = BTreeSet::new();
        // XML では親が子より先に現れる。非表示の親から子のサブプロセスへ伝播させる。
        for n in self.nodes().iter().filter(|n| n.kind().process_container()) {
            if n.collapsed() || n.parent().is_some_and(|p| hidden.contains(p)) {
                hidden.insert(n.id());
            }
        }
        hidden
    }
    pub fn visible_nodes(&self) -> impl DoubleEndedIterator<Item = &FlowNode> + Clone {
        let hidden = self.collapsed_ids();
        self.nodes()
            .iter()
            .filter(move |n| !self.is_review_only() || n.bounds().is_some())
            .filter(move |n| n.parent().is_none_or(|p| !hidden.contains(p)))
    }
    pub fn visible_data_links(&self) -> impl DoubleEndedIterator<Item = &crate::DataLink> + Clone {
        let tasks: BTreeSet<_> = if self.data_links().is_empty() {
            BTreeSet::new()
        } else {
            self.visible_nodes().map(FlowNode::id).collect()
        };
        self.data_links()
            .iter()
            .filter(move |link| tasks.contains(&link.task))
    }

    pub fn visible_artifacts(&self) -> impl Iterator<Item = &crate::Artifact> + Clone {
        use crate::Artifact;
        let hidden = if self.artifacts().is_empty() {
            BTreeSet::new()
        } else {
            self.collapsed_ids()
        };
        let hidden_nodes: BTreeSet<_> = if hidden.is_empty() {
            BTreeSet::new()
        } else {
            self.nodes()
                .iter()
                .filter(|n| n.parent().is_some_and(|p| hidden.contains(p)))
                .map(FlowNode::id)
                .collect()
        };
        self.artifacts()
            .iter()
            .filter(move |a| a.parent().is_none_or(|p| !hidden.contains(p)))
            .filter(move |a| !matches!(a,Artifact::Association{source,..} if hidden_nodes.contains(source)))
    }

    pub fn visible_flows(&self) -> impl DoubleEndedIterator<Item = &SequenceFlow> + Clone {
        let hidden = self.collapsed_ids();
        self.flows()
            .iter()
            .filter(move |f| !self.is_review_only() || f.layout().is_some())
            .filter(move |f| f.parent().is_none_or(|p| !hidden.contains(p)))
    }
    pub(super) fn inner_flow_end(&self, id: &ElementId) -> usize {
        let earlier: BTreeSet<_> = self
            .nodes()
            .iter()
            .take_while(|n| n.id() != id)
            .filter(|n| n.kind() == NodeKind::SubProcess)
            .map(FlowNode::id)
            .collect();
        self.flows()
            .partition_point(|f| f.parent().is_some_and(|p| p == id || earlier.contains(p)))
    }
    pub(super) fn check_event_subprocesses(
        &self,
        extra: Option<(&ElementId, &ElementId)>,
    ) -> Result<(), Reject> {
        let owners: BTreeSet<_> = self
            .nodes()
            .iter()
            .filter(|n| n.event_subprocess())
            .map(FlowNode::id)
            .collect();
        if self.nodes().iter().any(|n| {
            (n.start_interrupting().is_some() && n.parent().is_none_or(|p| !owners.contains(p)))
                || (n.kind() == NodeKind::MessageStart
                    && n.parent().is_some_and(|p| !owners.contains(p)))
        }) {
            return Err(Reject::InvalidTarget);
        }
        if owners.is_empty() {
            return Ok(());
        }
        let starts = crate::EventStarts::new(self);
        let mut entries = BTreeSet::new();
        for n in self.nodes() {
            if n.attachment().is_some_and(|a| owners.contains(&a.activity)) {
                return Err(Reject::InvalidTarget);
            }
            if n.event_subprocess() {
                let start = starts.unique(n).ok_or(Reject::InvalidTarget)?;
                if !start.kind().is_triggered_start() || n.activity_loop().is_some() {
                    return Err(Reject::InvalidTarget);
                }
                entries.insert(start.id());
            }
        }
        let edges = self
            .flows()
            .iter()
            .filter(|f| !f.is_message())
            .map(|f| (f.source(), f.target()));
        for (from, to) in edges.chain(extra) {
            if owners.contains(from) {
                return Err(Reject::InvalidSource);
            }
            if owners.contains(to) || entries.contains(to) {
                return Err(Reject::InvalidTarget);
            }
        }
        Ok(())
    }

    pub(super) fn check_scopes(&self) -> Result<(), Reject> {
        if let Some(owner) = self.subplane()
            && !self
                .nodes()
                .iter()
                .any(|n| n.id() == owner && n.kind() == NodeKind::SubProcess && n.collapsed())
        {
            return Err(Reject::InvalidTarget);
        }
        if self.subplane().is_some() && self.has_nested_content() {
            return Err(Reject::InvalidTarget);
        }
        let mut active = alloc::vec::Vec::new();
        let mut parents = BTreeMap::new();
        for node in self.nodes() {
            while active.last().copied() != node.parent() {
                active.pop().ok_or(Reject::InvalidTarget)?;
            }
            if let Some(id) = node.parent() {
                if node.kind() == NodeKind::Pool {
                    return Err(Reject::InvalidTarget);
                }
                parents.insert(node.id(), id);
            }
            if node.kind() == NodeKind::SubProcess {
                active.push(node.id());
            }
        }
        for f in self.flows() {
            if parents.get(f.source()).copied() != f.parent()
                || parents.get(f.target()).copied() != f.parent()
            {
                return Err(Reject::InvalidTarget);
            }
        }
        Ok(())
    }
}
