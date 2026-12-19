use super::{JoinHandle, ReportText, ReviewFailure, ReviewRequest, ReviewSession};

pub(super) struct Running {
    request: ReviewRequest,
    handle: JoinHandle<Result<ReportText, ReviewFailure>>,
}

impl Running {
    pub(super) fn new(
        request: ReviewRequest,
        handle: JoinHandle<Result<ReportText, ReviewFailure>>,
    ) -> Self {
        Self { request, handle }
    }
    pub(super) fn finished(&self) -> bool {
        self.handle.is_finished()
    }
    pub(super) fn finish(self, session: &mut ReviewSession<ReportText, ReviewFailure>) {
        let result = self
            .handle
            .join()
            .unwrap_or(Err(ReviewFailure::WorkerFailed));
        let _outcome = session.complete(&self.request, result);
    }
}
