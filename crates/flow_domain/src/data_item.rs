use crate::{Bounds, ElementId, Label};
use alloc::string::String;

/// プロセス直下の定義と、平面上に図示される参照。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataItem {
    Object {
        id: ElementId,
        name: Option<String>,
        collection: Option<bool>,
    },
    Reference {
        id: ElementId,
        name: Option<String>,
        target: crate::DataTarget,
        bounds: Bounds,
        label: Option<Label>,
    },
}
impl DataItem {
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
