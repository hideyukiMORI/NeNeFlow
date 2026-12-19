#[derive(Debug, PartialEq, Eq)]
pub enum ReviewRejection {
    UnconfirmedOrigin,
    MissingProcessId,
    DifferentProcess,
    DuplicateFlowId,
    DuplicateNodeId,
}
