use crate::{DuplicateId, LayoutRejection};

#[derive(Debug, PartialEq, Eq)]
pub enum DiagramRejection {
    InvalidLane,
    AlignmentOverlap,
    UnknownNode,
    UnknownFlow,
    DuplicateId(DuplicateId),
    MissingBounds,
    InvalidLayout(LayoutRejection),
    InvalidSource,
    InvalidTarget,
    InvalidCondition,
    InvalidDefault,
    InvalidOutgoing,
    TaskNameRequired,
}

impl From<LayoutRejection> for DiagramRejection {
    fn from(reason: LayoutRejection) -> Self {
        Self::InvalidLayout(reason)
    }
}
