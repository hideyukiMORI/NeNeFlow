use crate::{ReviewFailure, report_buffer::ReportBuffer};
use alloc::string::String;
use flow_review::{ChangeKind, ReviewReport, ReviewRequest};

pub struct ReportText {
    full: String,
    filtered: Option<String>,
}

impl ReportText {
    pub(crate) fn render(
        request: &ReviewRequest,
        report: &ReviewReport<'_>,
    ) -> Result<Self, ReviewFailure> {
        const LIMIT: usize = 16 * 1024 * 1024;
        let full = ReportBuffer::render(request, report, LIMIT)?;
        let filtered = (report.count(ChangeKind::Layout) > 0)
            .then(|| ReportBuffer::render(request, &report.without_layout(), LIMIT))
            .transpose()?;
        Ok(Self { full, filtered })
    }
    pub fn full(&self) -> &str {
        &self.full
    }
    pub fn without_layout(&self) -> &str {
        self.filtered.as_deref().unwrap_or(&self.full)
    }
}
