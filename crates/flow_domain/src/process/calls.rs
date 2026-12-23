use super::{Arc, ElementId, Process, Vec};
use crate::{CallKind, DiagramRejection as Reject, FlowNode, NodeKind, RootDefinition as Root};

impl Process {
    pub fn call_targets(&self) -> impl Iterator<Item = (&ElementId, CallKind, Option<&str>)> {
        self.diagrams()
            .filter_map(|page| Some((page.id()?, CallKind::Process, page.name())))
            .chain(self.roots.iter().filter_map(|root| {
                let (id, kind) = root.global_call()?;
                let (Root::GlobalTask { name, .. } | Root::GlobalUserTask { name, .. }) = root
                else {
                    return None;
                };
                Some((id, kind, name.as_deref()))
            }))
    }

    pub fn can_add_process(&self) -> bool {
        self.id().is_some()
            && self.collaboration_scope().is_none()
            && self.participant().is_none()
            && self.pools().next().is_none()
            && self.subplane().is_none()
            && !self.is_review_only()
    }

    pub fn created_target(
        &self,
        id: ElementId,
        kind: CallKind,
        name: &str,
    ) -> Result<Self, Reject> {
        self.check_new_id(&id).map_err(Reject::DuplicateId)?;
        if name.trim().is_empty() {
            return Err(Reject::TaskNameRequired);
        }
        let mut next = self.clone();
        let name = Some(name.into());
        match kind {
            CallKind::Process => {
                if !self.can_add_process() {
                    return Err(Reject::InvalidTarget);
                }
                let mut page = Self::new(Some(id), None, Vec::new());
                page.name = name;
                Arc::make_mut(&mut next.pages).push(page);
            }
            CallKind::Task => Arc::make_mut(&mut next.roots).push(Root::GlobalTask { id, name }),
            CallKind::UserTask => {
                Arc::make_mut(&mut next.roots).push(Root::GlobalUserTask { id, name })
            }
            CallKind::Unspecified => return Err(Reject::InvalidTarget),
        }
        Ok(next)
    }

    pub fn replaced_page(&self, page: Self) -> Result<Self, Reject> {
        let mut pages = self.pages.as_ref().clone();
        let old = pages
            .iter_mut()
            .find(|p| p.id() == page.id())
            .ok_or(Reject::InvalidTarget)?;
        *old = page;
        let result = self.clone().with_process_diagrams(pages)?;
        result.check_edit_rules()?;
        Ok(result)
    }

    pub fn placed_call(
        &self,
        id: ElementId,
        xy: (f64, f64),
        target: (&ElementId, CallKind, Option<&str>),
    ) -> Result<Self, Reject> {
        let (to, kind, name) = target;
        let node_kind = NodeKind::CallActivity(kind);
        let bounds = node_kind
            .initial_bounds(xy.0, xy.1)
            .map_err(Reject::InvalidLayout)?;
        let mut node = FlowNode::placed(id, node_kind, name, bounds)?;
        node.set_call(kind, to.clone());
        self.with_added_node(self.scoped_node(node.with_collapsed(true))?)
            .map_err(Reject::DuplicateId)
    }

    pub fn assigned_call(
        &self,
        id: &ElementId,
        to: &ElementId,
        kind: CallKind,
    ) -> Result<Self, Reject> {
        let mut next = self.clone();
        let node = Arc::make_mut(&mut next.nodes)
            .iter_mut()
            .find(|node| node.id() == id && node.kind().is_call())
            .ok_or(Reject::InvalidTarget)?;
        if node.called_element() != Some(to) {
            node.set_call(kind, to.clone());
            *node = node.clone().with_collapsed(true);
        }
        Ok(next)
    }
}
