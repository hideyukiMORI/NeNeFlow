use crate::{ReviewFailure, report_buffer::ReportBuffer};
use alloc::string::String;
use flow_review::{ChangeKind, ReviewReport, ReviewRequest};

pub struct ReportText {
    diagrams: alloc::sync::Arc<flow_view::Diagrams>,
    full: String,
    filtered: Option<String>,
}

impl ReportText {
    pub(crate) fn render(
        request: &ReviewRequest,
        report: &ReviewReport<'_>,
        pair: &flow_storage::ParsedPair,
    ) -> Result<Self, ReviewFailure> {
        const LIMIT: usize = 16 * 1024 * 1024;
        let full = ReportBuffer::render(request, report, LIMIT)?;
        let filtered = (report.count(ChangeKind::Layout) > 0)
            .then(|| ReportBuffer::render(request, &report.without_layout(), LIMIT))
            .transpose()?;
        let diagrams = alloc::sync::Arc::new(flow_view::Diagrams::project(
            pair.old_process(),
            pair.new_process(),
            [
                report.count(ChangeKind::Condition),
                report.count(ChangeKind::Layout),
                report.pending_count(),
            ],
        ));
        Ok(Self {
            full,
            filtered,
            diagrams,
        })
    }
    pub fn presentation(&self, mode: flow_view::LayoutVisibility) -> flow_view::Presentation {
        let text = match mode {
            flow_view::LayoutVisibility::Visible => self.full(),
            flow_view::LayoutVisibility::Hidden => self.without_layout(),
        };
        flow_view::Presentation::Review(text.into(), self.diagrams.clone())
    }
    pub fn full(&self) -> &str {
        &self.full
    }
    pub fn without_layout(&self) -> &str {
        self.filtered.as_deref().unwrap_or(&self.full)
    }
}
