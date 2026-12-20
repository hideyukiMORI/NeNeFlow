use crate::{ReportText, ReviewFailure};

use crate::review_source::ReviewSource;
use flow_review::{Origin, ReviewRequest, review_flows};
use flow_storage::InputPair;

pub(crate) struct ReviewJob {
    request: ReviewRequest,
    source: ReviewSource,
    origin: Origin,
}

impl ReviewJob {
    pub(crate) fn new(request: ReviewRequest, source: ReviewSource, origin: Origin) -> Self {
        Self {
            request,
            source,
            origin,
        }
    }

    pub(crate) fn request(&self) -> &ReviewRequest {
        &self.request
    }

    pub(crate) fn run(self) -> Result<ReportText, ReviewFailure> {
        let request = &self.request;
        let pair = match self.source {
            ReviewSource::Files(old, new) => InputPair::open(request, &old, &new)
                .map_err(ReviewFailure::Open)?
                .parse_bpmn(request)
                .map_err(ReviewFailure::Parse)?,
            ReviewSource::Versions(pair) => *pair,
        };
        let report = review_flows(request, pair.old_process(), pair.new_process(), self.origin)
            .map_err(ReviewFailure::Compare)?;
        ReportText::render(request, &report, &pair)
    }
}
