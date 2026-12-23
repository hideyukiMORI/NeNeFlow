use crate::{Category, ElementId};
use alloc::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RootDefinition {
    Category(Category),
    Item {
        id: ElementId,
        kind: Option<crate::ItemKind>,
        collection: Option<bool>,
    },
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
        attributes: crate::StoreAttributes,
    },
    Error {
        id: ElementId,
        name: Option<String>,
        code: Option<String>,
    },
    Escalation {
        id: ElementId,
        name: Option<String>,
        code: Option<String>,
    },
    Signal {
        id: ElementId,
        name: Option<String>,
    },
    Message {
        id: ElementId,
        name: Option<String>,
    },
}

impl RootDefinition {
    pub fn item_id(&self) -> Option<&ElementId> {
        if let Self::Item { id, .. } = self {
            Some(id)
        } else {
            None
        }
    }
    pub fn global_call(&self) -> Option<(&ElementId, crate::CallKind)> {
        match self {
            Self::GlobalTask { id, .. } => Some((id, crate::CallKind::Task)),
            Self::GlobalUserTask { id, .. } => Some((id, crate::CallKind::UserTask)),
            Self::Signal { .. }
            | Self::Error { .. }
            | Self::Escalation { .. }
            | Self::Category(_)
            | Self::Message { .. }
            | Self::Store { .. }
            | Self::Item { .. } => None,
        }
    }
    pub fn category(&self) -> Option<&Category> {
        match self {
            Self::Category(category) => Some(category),
            Self::Message { .. }
            | Self::Store { .. }
            | Self::GlobalTask { .. }
            | Self::Signal { .. }
            | Self::Error { .. }
            | Self::Escalation { .. }
            | Self::GlobalUserTask { .. }
            | Self::Item { .. } => None,
        }
    }
    pub fn store_id(&self) -> Option<&ElementId> {
        match self {
            Self::Store { id, .. } => Some(id),
            Self::Message { .. }
            | Self::Category(_)
            | Self::GlobalTask { .. }
            | Self::Signal { .. }
            | Self::Error { .. }
            | Self::Escalation { .. }
            | Self::GlobalUserTask { .. }
            | Self::Item { .. } => None,
        }
    }
    pub fn error_id(&self) -> Option<&ElementId> {
        match self {
            Self::Error { id, .. } => Some(id),
            Self::Category(_)
            | Self::Escalation { .. }
            | Self::GlobalTask { .. }
            | Self::GlobalUserTask { .. }
            | Self::Message { .. }
            | Self::Signal { .. }
            | Self::Store { .. }
            | Self::Item { .. } => None,
        }
    }
    pub fn signal_id(&self) -> Option<&ElementId> {
        match self {
            Self::Signal { id, .. } => Some(id),
            Self::Category(_)
            | Self::Message { .. }
            | Self::Error { .. }
            | Self::Escalation { .. }
            | Self::Store { .. }
            | Self::GlobalTask { .. }
            | Self::GlobalUserTask { .. }
            | Self::Item { .. } => None,
        }
    }
    pub fn escalation_id(&self) -> Option<&ElementId> {
        match self {
            Self::Escalation { id, .. } => Some(id),
            Self::Error { .. }
            | Self::Signal { .. }
            | Self::Category(_)
            | Self::Message { .. }
            | Self::Store { .. }
            | Self::GlobalTask { .. }
            | Self::GlobalUserTask { .. }
            | Self::Item { .. } => None,
        }
    }
    pub fn message_id(&self) -> Option<&ElementId> {
        match self {
            Self::Category(_)
            | Self::Store { .. }
            | Self::GlobalTask { .. }
            | Self::Signal { .. }
            | Self::Error { .. }
            | Self::Escalation { .. }
            | Self::GlobalUserTask { .. }
            | Self::Item { .. } => None,
            Self::Message { id, .. } => Some(id),
        }
    }
}
