use crate::FlowReview;
use alloc::boxed::Box;
use flow_domain::ComparisonLimits;

#[derive(Debug, PartialEq, Eq)]
pub struct ReviewReport<'a> {
    collaboration: Option<&'a flow_domain::CollaborationScope>,
    pages: usize,
    rows: Box<[FlowReview<'a>]>,
    old: ComparisonLimits,
    new: ComparisonLimits,
}

impl<'a> ReviewReport<'a> {
    pub(crate) fn new(
        rows: Box<[FlowReview<'a>]>,
        old: ComparisonLimits,
        new: ComparisonLimits,
        document: &'a flow_domain::Process,
    ) -> Self {
        Self {
            rows,
            old,
            new,
            collaboration: document.collaboration_scope(),
            pages: document.diagrams().count(),
        }
    }
    pub(crate) fn pages(&self) -> usize {
        self.pages
    }
    pub fn collaboration(&self) -> Option<&'a flow_domain::CollaborationScope> {
        self.collaboration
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
    pub fn changes(&self) -> impl Iterator<Item = crate::ChangeItem<'_, 'a>> {
        self.rows.iter().flat_map(crate::ChangeItem::project)
    }

    pub fn visible_changes(
        &self,
        mode: crate::LayoutVisibility,
    ) -> impl Iterator<Item = crate::ChangeItem<'_, 'a>> {
        self.changes().filter(move |item| match mode {
            crate::LayoutVisibility::Visible => true,
            crate::LayoutVisibility::Hidden => item.kind() != crate::ChangeKind::Layout,
        })
    }

    pub fn count(&self, kind: crate::ChangeKind) -> usize {
        self.changes().filter(|item| item.kind() == kind).count()
    }

    pub fn without_layout(&self) -> impl core::fmt::Display + '_ {
        crate::report_lines::ReportLines::WithoutLayout(self)
    }
    pub fn pending_count(&self) -> usize {
        self.count(crate::ChangeKind::Pending)
    }
}
