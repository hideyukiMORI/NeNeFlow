use crate::{BranchRole, ElementId};
use core::num::NonZeroUsize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlowSource {
    Node(ElementId),
    ActivityDefault(ElementId),
    Branch {
        id: ElementId,
        role: BranchRole,
        document: NonZeroUsize,
        outgoing: Option<NonZeroUsize>,
    },
}

impl FlowSource {
    pub fn is_default(&self) -> bool {
        matches!(
            self,
            Self::ActivityDefault(_)
                | Self::Branch {
                    role: BranchRole::Default,
                    ..
                }
        )
    }

    pub fn id(&self) -> &ElementId {
        match self {
            Self::Node(id) | Self::ActivityDefault(id) | Self::Branch { id, .. } => id,
        }
    }
}
