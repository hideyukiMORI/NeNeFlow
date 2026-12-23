use super::{ElementId, FlowNode, Process, Reject, SequenceFlow};
use alloc::sync::Arc;

impl Process {
    pub fn join_head(&self, id: &ElementId) -> Option<&ElementId> {
        self.join_edges(id).ok().map(|(head, _)| head.id())
    }

    fn disposable_end(&self, n: &FlowNode) -> bool {
        self.documentation(n.id()).is_empty() && !self.artifacts().iter().any(|item|
          matches!(item,crate::Artifact::Association{source,target,..} if source==n.id() || target==n.id()))
    }

    fn join_edges(&self, id: &ElementId) -> Result<(&SequenceFlow, &SequenceFlow), Reject> {
        let peer = self.link_peer(id).ok_or(Reject::InvalidTarget)?;
        let node = self.node(id)?;
        if !self.link_editable() || !self.disposable_end(node) || !self.disposable_end(peer) {
            return Err(Reject::InvalidTarget);
        }
        let (a, b) = if node.kind().is_throwing() {
            (node, peer)
        } else {
            (peer, node)
        };
        let mut attached = self.flows().iter().filter(|f| {
            [f.source(), f.target()]
                .iter()
                .any(|k| *k == a.id() || *k == b.id())
        });
        let first = attached.next().ok_or(Reject::InvalidTarget)?;
        let second = attached.next().ok_or(Reject::InvalidTarget)?;
        let (head, tail) = if first.target() == a.id() {
            (first, second)
        } else {
            (second, first)
        };
        if attached.next().is_some()
            || head.target() != a.id()
            || tail.source() != b.id()
            || head.source() == b.id()
            || tail.target() == a.id()
            || head.is_message()
            || tail.is_message()
            || tail.name().is_some()
            || tail.immediate().is_some()
            || tail.label().is_some()
            || !self.documentation(tail.id()).is_empty()
            || tail.condition() != crate::Condition::Absent
        {
            return Err(Reject::InvalidTarget);
        }
        Ok((head, tail))
    }

    pub fn joined_link(&self, id: &ElementId) -> Result<Self, Reject> {
        let (head, tail) = self.join_edges(id)?;
        let mut next = self.clone();
        next.direct_target(head.id(), tail.target())?;
        next.edit_flows().retain(|f| f.id() != tail.id());
        Arc::make_mut(&mut next.nodes)
            .retain(|n| n.id() != head.target() && n.id() != tail.source());
        next.refresh_members();
        next.refresh_orders()?;
        next.refresh_model();
        next.refresh_plane();
        next.check_edit_rules()?;
        Ok(next)
    }
}
