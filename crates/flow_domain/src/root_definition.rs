use crate::{Category, ElementId};
use alloc::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RootDefinition {
    Category(Category),
    Store { id: ElementId, name: Option<String> },
    Message { id: ElementId, name: Option<String> },
}

impl RootDefinition {
    pub fn category(&self) -> Option<&Category> {
        match self {
            Self::Category(category) => Some(category),
            Self::Message { .. } | Self::Store { .. } => None,
        }
    }
    pub fn store_id(&self) -> Option<&ElementId> {
        match self {
            Self::Store { id, .. } => Some(id),
            Self::Message { .. } | Self::Category(_) => None,
        }
    }
    pub fn message_id(&self) -> Option<&ElementId> {
        match self {
            Self::Category(_) | Self::Store { .. } => None,
            Self::Message { id, .. } => Some(id),
        }
    }
}
