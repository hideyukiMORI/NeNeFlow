#[derive(Debug, PartialEq, Eq)]
pub enum ReviewRejection {
    Cancelled,
    UnconfirmedOrigin,
    MissingProcessId,
    DifferentProcess,
    DifferentCollaboration,
    DifferentOwner,
    DuplicateFlowId,
    DuplicateNodeId,
    DuplicateAnnotationId,
    DuplicateDataLinkId,
    DuplicateDataId,
    DuplicateDefinitionId,
}
