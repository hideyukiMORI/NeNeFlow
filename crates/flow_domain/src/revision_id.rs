use crate::BusinessId;
use core::num::NonZeroU32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct RevisionId {
    business: BusinessId,
    number: NonZeroU32,
}
impl RevisionId {
    pub(crate) fn first(business: BusinessId) -> Self {
        Self {
            business,
            number: NonZeroU32::MIN,
        }
    }
    pub(crate) fn next(self) -> Option<Self> {
        Some(Self {
            business: self.business,
            number: NonZeroU32::new(self.number.get().checked_add(1)?)?,
        })
    }
    pub fn business(self) -> BusinessId {
        self.business
    }
    pub fn number(self) -> u32 {
        self.number.get()
    }
}
