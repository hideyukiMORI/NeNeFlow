#[derive(Debug, PartialEq, Eq)]
pub enum LedgerFailure {
    Format,
    BackupExtension,
    BackupVersion,
    DamagedBackup,
    ChangedSource,
    Version,
    Name,
    Guide,
    Maintenance,
    ReviewOwner,
    Document,
    Reason,
    DraftExists,
    MissingDraft,
    Revision,
    Unavailable,
    Size,
    Storage(crate::FileFailure),
}
impl From<crate::FileFailure> for LedgerFailure {
    fn from(reason: crate::FileFailure) -> Self {
        Self::Storage(reason)
    }
}
