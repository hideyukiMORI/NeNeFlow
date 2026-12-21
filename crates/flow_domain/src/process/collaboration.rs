use super::Process;
use crate::{Bounds, FlowNode, NodeKind};
impl Process {
    pub fn pools(&self) -> impl Iterator<Item = &FlowNode> {
        self.nodes().iter().filter(|n| n.kind() == NodeKind::Pool)
    }

    /// 内部プールは作図のたびに同じ規則で再計算する。余白に外部ラベルを収める。
    pub fn local_pool(&self) -> Option<Bounds> {
        self.pools().next()?;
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
