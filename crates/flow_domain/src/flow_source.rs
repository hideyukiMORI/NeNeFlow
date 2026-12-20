use crate::{BranchRole, ElementId};
use core::num::NonZeroUsize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlowSource {
    Node(ElementId),
    Exclusive {
        id: ElementId,
        role: BranchRole,
        document: NonZeroUsize,
        outgoing: Option<NonZeroUsize>,
    },
}

impl FlowSource {
    pub fn id(&self) -> &ElementId {
        match self {
            Self::Node(id) | Self::Exclusive { id, .. } => id,
        }
    }
}
