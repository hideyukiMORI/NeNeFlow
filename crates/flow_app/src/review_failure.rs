use flow_review::ReviewRejection;
use flow_storage::{OpenFailure, PairFailure};

#[derive(Debug, PartialEq, Eq)]
pub enum ReviewFailure {
    Open(OpenFailure),
    Parse(PairFailure),
    Compare(ReviewRejection),
    Cancelled,
    ReportTooLarge,
    StartFailed,
    WorkerFailed,
}
