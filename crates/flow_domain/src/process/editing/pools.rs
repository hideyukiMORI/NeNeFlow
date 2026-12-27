use super::{Process, Reject};
use crate::{CollaborationScope, ElementId, FlowNode, NodeKind};
use alloc::{collections::BTreeMap, sync::Arc, vec::Vec};

impl Process {
    /// 既存の定義、別図、文書属性を空の通信図で置き換えない。
    pub fn can_start_communication(&self) -> bool {
        self.id().is_some()
            && self.nodes().is_empty()
            && self == &Self::new(self.id().cloned(), None, Vec::new())
    }

    pub fn started_communication(
        &self,
        pools: [ElementId; 2],
        second: ElementId,
        flow: ElementId,
    ) -> Result<Self, Reject> {
        if !self.can_start_communication() {
            return Err(Reject::InvalidTarget);
        }
        let first = self.id().ok_or(Reject::InvalidTarget)?.clone();
        let scope = CollaborationScope::new(
            ElementId::parse("Collaboration_1").map_err(|_| Reject::InvalidTarget)?,
            core::iter::empty(),
            BTreeMap::new(),
            0,
        );
        let mut next = Self::new(None, None, Vec::new()).with_collaboration_scope(Some(scope));
        for (index, process, name, y) in [(0, first, "依頼元", 40.), (1, second, "受付先", 240.)]
        {
            let node = FlowNode::placed(
                pools[index].clone(),
                NodeKind::Pool,
                Some(name),
                NodeKind::Pool.initial_bounds(120., y)?,
            )?;
            next = next.append_pool(node, process)?;
        }
        next.with_connection(flow, &pools[0], &pools[1])
    }

    pub fn added_internal_pool(&self, node: FlowNode, process: ElementId) -> Result<Self, Reject> {
        if self.is_review_only() || self.names_only() || !self.pool_communication() {
            return Err(Reject::InvalidTarget);
        }
        self.append_pool(node, process)
    }

    fn append_pool(&self, mut node: FlowNode, process: ElementId) -> Result<Self, Reject> {
        if node.kind() != NodeKind::Pool || node.parent().is_some() || node.bounds().is_none() {
            return Err(Reject::InvalidTarget);
        }
        node.set_process_scope(Some(Arc::new(process.clone())));
        let key = node.id().clone();
        let mut next = self
            .with_added_node(node.with_pool_horizontal(Some(true)))
            .map_err(Reject::DuplicateId)?;
        next.check_new_id(&process).map_err(Reject::DuplicateId)?;
        let scope = next
            .collaboration_scope
            .as_mut()
            .ok_or(Reject::InvalidTarget)?;
        Arc::make_mut(scope).add_party(key, process);
        Ok(next)
    }
}
