#[derive(Debug, PartialEq, Eq)]
pub enum ReviewRejection {
    Cancelled,
    UnconfirmedOrigin,
    MissingProcessId,
    DifferentProcess,
    DuplicateFlowId,
    DuplicateNodeId,
    DuplicateAnnotationId,
}
