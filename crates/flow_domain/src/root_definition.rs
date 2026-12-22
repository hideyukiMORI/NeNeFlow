use crate::{Category, ElementId};
use alloc::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RootDefinition {
    Category(Category),
    GlobalTask {
        id: ElementId,
        name: Option<String>,
    },
    GlobalUserTask {
        id: ElementId,
        name: Option<String>,
    },
    Store {
        id: ElementId,
        name: Option<String>,
    },
    Escalation {
        id: ElementId,
        name: Option<String>,
        code: Option<String>,
    },
    Message {
        id: ElementId,
        name: Option<String>,
    },
}

impl RootDefinition {
    pub fn global_call(&self) -> Option<(&ElementId, crate::CallKind)> {
        match self {
            Self::GlobalTask { id, .. } => Some((id, crate::CallKind::Task)),
            Self::GlobalUserTask { id, .. } => Some((id, crate::CallKind::UserTask)),
            Self::Escalation { .. }
            | Self::Category(_)
            | Self::Message { .. }
            | Self::Store { .. } => None,
        }
    }
    pub fn category(&self) -> Option<&Category> {
        match self {
            Self::Category(category) => Some(category),
            Self::Message { .. }
            | Self::Store { .. }
            | Self::GlobalTask { .. }
            | Self::Escalation { .. }
            | Self::GlobalUserTask { .. } => None,
        }
    }
    pub fn store_id(&self) -> Option<&ElementId> {
        match self {
            Self::Store { id, .. } => Some(id),
            Self::Message { .. }
            | Self::Category(_)
            | Self::GlobalTask { .. }
            | Self::Escalation { .. }
            | Self::GlobalUserTask { .. } => None,
        }
    }
    pub fn escalation_id(&self) -> Option<&ElementId> {
        match self {
            Self::Escalation { id, .. } => Some(id),
            Self::Category(_)
            | Self::Message { .. }
            | Self::Store { .. }
            | Self::GlobalTask { .. }
            | Self::GlobalUserTask { .. } => None,
        }
    }
    pub fn message_id(&self) -> Option<&ElementId> {
        match self {
            Self::Category(_)
            | Self::Store { .. }
            | Self::GlobalTask { .. }
            | Self::Escalation { .. }
            | Self::GlobalUserTask { .. } => None,
            Self::Message { id, .. } => Some(id),
        }
    }
}
