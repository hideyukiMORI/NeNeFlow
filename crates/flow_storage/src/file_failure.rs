#[derive(Debug, PartialEq, Eq)]
pub enum FileFailure {
    Read,
    Write,
    Conflict,
    Verify,
    Extension,
    OriginalProtected,
    Format(crate::BpmnFailure),
}
