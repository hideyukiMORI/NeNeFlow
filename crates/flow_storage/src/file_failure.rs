#[derive(Debug, PartialEq, Eq)]
pub enum FileFailure {
    Read,
    Write,
    Conflict,
    Verify,
    Extension,
    Format(crate::BpmnFailure),
}
