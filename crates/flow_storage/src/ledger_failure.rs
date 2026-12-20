#[derive(Debug, PartialEq, Eq)]
pub enum LedgerFailure {
    Format,
    Version,
    Name,
    Unavailable,
    Size,
    Storage(crate::FileFailure),
}
impl From<crate::FileFailure> for LedgerFailure {
    fn from(reason: crate::FileFailure) -> Self {
        Self::Storage(reason)
    }
}
