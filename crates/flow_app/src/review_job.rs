use crate::{ReviewFailure, report_buffer::ReportBuffer};
use alloc::string::String;
use flow_review::{Origin, ReviewRequest, review_flows};
use flow_storage::InputPair;
use std::path::PathBuf;

pub(crate) struct ReviewJob {
    request: ReviewRequest,
    old: PathBuf,
    new: PathBuf,
    origin: Origin,
}

impl ReviewJob {
    pub(crate) fn new(request: ReviewRequest, old: PathBuf, new: PathBuf, origin: Origin) -> Self {
        Self {
            request,
            old,
            new,
            origin,
        }
    }

    pub(crate) fn request(&self) -> &ReviewRequest {
        &self.request
    }

    pub(crate) fn run(self) -> Result<String, ReviewFailure> {
        let request = &self.request;
        let inputs = InputPair::open(request, &self.old, &self.new).map_err(ReviewFailure::Open)?;
        let pair = inputs.parse_bpmn(request).map_err(ReviewFailure::Parse)?;
        drop(inputs);
        let report = review_flows(request, pair.old_process(), pair.new_process(), self.origin)
            .map_err(ReviewFailure::Compare)?;
        ReportBuffer::render(request, &report, 16 * 1024 * 1024)
    }
}
