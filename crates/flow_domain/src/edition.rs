use crate::{BusinessId, RevisionId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edition {
    Current(RevisionId),
    Historical(RevisionId),
    Draft(BusinessId),
}
impl Edition {
    pub fn business(self) -> BusinessId {
        match self {
            Self::Current(rev) | Self::Historical(rev) => rev.business(),
            Self::Draft(id) => id,
        }
    }
}
