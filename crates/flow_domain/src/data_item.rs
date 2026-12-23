use crate::{Bounds, ElementId, Label};
use alloc::string::String;

/// プロセス直下の定義と、平面上に図示される参照。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataItem {
    Object {
        id: ElementId,
        name: Option<String>,
        subject: Option<ElementId>,
        collection: Option<bool>,
        state: Option<crate::DataState>,
    },
    Reference {
        id: ElementId,
        name: Option<String>,
        subject: Option<ElementId>,
        target: crate::DataTarget,
        state: Option<crate::DataState>,
        bounds: Bounds,
        label: Option<Label>,
    },
}
impl DataItem {
    pub fn subject(&self) -> Option<&ElementId> {
        match self {
            Self::Object { subject, .. } | Self::Reference { subject, .. } => subject.as_ref(),
        }
    }
    pub fn state_name(&self) -> Option<&str> {
        self.state()?
            .name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
    }

    /// この要素に直接指定された状態。参照先の状態は引き継がない。
    pub fn state(&self) -> Option<&crate::DataState> {
        match self {
            Self::Object { state, .. } | Self::Reference { state, .. } => state.as_ref(),
        }
    }

    pub fn is_collection(&self) -> bool {
        matches!(
            self,
            Self::Object {
                collection: Some(true),
                ..
            }
        )
    }

    pub fn id(&self) -> &ElementId {
        match self {
            Self::Object { id, .. } | Self::Reference { id, .. } => id,
        }
    }
    pub fn label(&self) -> Option<&Label> {
        match self {
            Self::Object { .. } => None,
            Self::Reference { label, .. } => label.as_ref(),
        }
    }
    pub fn bounds(&self) -> Option<&Bounds> {
        match self {
            Self::Object { .. } => None,
            Self::Reference { bounds, .. } => Some(bounds),
        }
    }
}
