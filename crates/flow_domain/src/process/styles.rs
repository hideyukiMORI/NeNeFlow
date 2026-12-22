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
    pub fn valid_styles(&self) -> bool {
        let ids: BTreeSet<_> = self.styles().iter().map(LabelStyle::id).collect();
        ids.len() == self.styles().len()
            && self
                .nodes()
                .iter()
                .filter_map(FlowNode::label_style)
                .chain(self.flows().iter().filter_map(SequenceFlow::label_style))
                .chain(self.participant().and_then(|p| p.style.as_ref()))
                .all(|id| ids.contains(id))
    }
}
