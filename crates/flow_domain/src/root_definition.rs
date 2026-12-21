use crate::{Category, ElementId};
use alloc::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RootDefinition {
    Category(Category),
    Message { id: ElementId, name: Option<String> },
}

impl RootDefinition {
    pub fn category(&self) -> Option<&Category> {
        match self {
            Self::Category(category) => Some(category),
            Self::Message { .. } => None,
        }
    }
    pub fn message_id(&self) -> Option<&ElementId> {
        match self {
            Self::Category(_) => None,
            Self::Message { id, .. } => Some(id),
        }
    }
}
