use crate::FlowReview;
use alloc::boxed::Box;
use flow_domain::ComparisonLimits;

#[derive(Debug, PartialEq, Eq)]
pub struct ReviewReport<'a> {
    rows: Box<[FlowReview<'a>]>,
    old: ComparisonLimits,
    new: ComparisonLimits,
}

impl<'a> ReviewReport<'a> {
    pub(crate) fn new(
        rows: Box<[FlowReview<'a>]>,
        old: ComparisonLimits,
        new: ComparisonLimits,
    ) -> Self {
        Self { rows, old, new }
    }
    pub fn rows(&self) -> &[FlowReview<'a>] {
        &self.rows
    }
    pub fn old_limits(&self) -> &ComparisonLimits {
        &self.old
    }
    pub fn new_limits(&self) -> &ComparisonLimits {
        &self.new
    }
    pub fn pending_count(&self) -> usize {
        self.rows
            .iter()
            .filter(|row| match row {
                FlowReview::Matched(_) => false,
                FlowReview::OldOnly(_) | FlowReview::NewOnly(_) => true,
            })
            .count()
    }
}
