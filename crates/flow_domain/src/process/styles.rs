use super::Process;
use crate::{FlowNode, LabelStyle, SequenceFlow};
use alloc::{collections::BTreeSet, sync::Arc, vec::Vec};
impl Process {
    pub fn styles(&self) -> &[LabelStyle] {
        &self.styles
    }
    pub fn with_styles(mut self, styles: Vec<LabelStyle>) -> Self {
        self.styles = Arc::new(styles);
        self
    }
    pub(super) fn labels(&self) -> impl Iterator<Item = &crate::Label> {
        self.nodes()
            .iter()
            .filter_map(FlowNode::label)
            .chain(self.flows().iter().filter_map(SequenceFlow::label))
            .chain(self.artifacts().iter().filter_map(crate::Artifact::label))
            .chain(self.data().iter().filter_map(crate::DataItem::label))
            .chain(self.lane_parent().and_then(|parent| parent.lane.label()))
            .chain(self.lanes().iter().filter_map(crate::Lane::label))
            .chain(self.participant().and_then(|p| p.label.as_ref()))
    }
    pub fn valid_styles(&self) -> bool {
        let ids: BTreeSet<_> = self.styles().iter().map(LabelStyle::id).collect();
        ids.len() == self.styles().len()
            && self
                .labels()
                .filter_map(|label| label.style.as_ref())
                .all(|id| ids.contains(id))
    }
}
