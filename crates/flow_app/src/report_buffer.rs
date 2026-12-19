use crate::ReviewFailure;
use alloc::string::String;
use core::fmt::{self, Write};
use flow_review::{ReviewReport, ReviewRequest};

pub(crate) struct ReportBuffer<'a> {
    request: &'a ReviewRequest,
    output: String,
    limit: usize,
}

impl Write for ReportBuffer<'_> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        if self.request.is_cancelled() || text.len() > self.limit - self.output.len() {
            return Err(fmt::Error);
        }
        self.output.push_str(text);
        Ok(())
    }
}

impl ReportBuffer<'_> {
    pub(crate) fn render(
        request: &ReviewRequest,
        report: &ReviewReport<'_>,
        limit: usize,
    ) -> Result<String, ReviewFailure> {
        let mut buffer = ReportBuffer {
            request,
            output: String::new(),
            limit,
        };
        let result = write!(buffer, "{report}");
        if request.is_cancelled() {
            return Err(ReviewFailure::Cancelled);
        }
        result.map_err(|_| ReviewFailure::ReportTooLarge)?;
        Ok(buffer.output)
    }
}
