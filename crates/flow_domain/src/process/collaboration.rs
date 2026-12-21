use super::Process;
use crate::{Bounds, FlowNode, NodeKind};
impl Process {
    pub fn pools(&self) -> impl Iterator<Item = &FlowNode> {
        self.nodes().iter().filter(|n| n.kind() == NodeKind::Pool)
    }

    pub fn participant(&self) -> Option<&crate::Participant> {
        self.participant.as_deref()
    }
    pub fn with_participant(mut self, value: Option<crate::Participant>) -> Self {
        self.participant = value.map(alloc::sync::Arc::new);
        self
    }
    /// プロセス内の作図・採番で再利用してはいけない文書側の識別子。
    pub fn document_ids(&self) -> impl Iterator<Item = &crate::ElementId> {
        self.definitions()
            .id()
            .into_iter()
            .chain(
                self.nodes()
                    .iter()
                    .filter_map(|n| n.activity_loop()?.id.as_ref()),
            )
            .chain(self.nodes().iter().filter_map(crate::FlowNode::event_id))
            .chain(
                self.nodes()
                    .iter()
                    .filter_map(|n| n.event_expression()?.id.as_ref()),
            )
            .chain(
                self.flows()
                    .iter()
                    .filter_map(crate::SequenceFlow::condition_id),
            )
            .chain(self.lane_set_id())
            .chain(self.lane_parent().map(|parent| parent.lane.id()))
            .chain(
                self.lane_parent()
                    .and_then(|parent| parent.child_set.as_ref()),
            )
            .chain(self.categories().flat_map(crate::Category::ids))
            .chain(self.global_calls().map(|(id, _)| id))
            .chain(self.message_ids())
            .chain(self.escalation_ids())
            .chain(self.signal_ids())
            .chain(self.error_ids())
            .chain(self.store_ids())
            .chain(self.artifacts().iter().map(crate::Artifact::id))
            .chain(self.data().iter().map(crate::DataItem::id))
            .chain(self.labels().filter_map(|label| label.id.as_ref()))
            .chain(
                self.notes
                    .values()
                    .flatten()
                    .filter_map(|note| note.id.as_ref()),
            )
            .chain(
                self.participant()
                    .into_iter()
                    .flat_map(|p| [&p.id, &p.collaboration]),
            )
            .chain(self.styles().iter().map(crate::LabelStyle::id))
    }
    /// 取り込んだ内部プールの位置を保つ。自動生成のときは余白を再計算する。
    pub fn local_pool(&self) -> Option<Bounds> {
        if let Some(p) = self.participant() {
            return Some(p.bounds.clone());
        }
        self.pools().next()?;
        if self.pools().any(FlowNode::internal_pool) {
            return None;
        }
        let mut left = f64::INFINITY;
        let mut top = f64::INFINITY;
        let mut right = f64::NEG_INFINITY;
        let mut bottom = f64::NEG_INFINITY;
        for b in self
            .nodes()
            .iter()
            .filter(|n| n.kind() != NodeKind::Pool)
            .filter_map(FlowNode::bounds)
            .chain(self.lanes().iter().map(crate::Lane::bounds))
        {
            left = left.min(b.origin().x());
            top = top.min(b.origin().y());
            right = right.max(b.origin().x() + b.width());
            bottom = bottom.max(b.origin().y() + b.height());
        }
        Bounds::new(
            left - 26.,
            top - 28.,
            right - left + 52.,
            bottom - top + 64.,
        )
        .ok()
    }
}
