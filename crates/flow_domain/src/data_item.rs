use crate::{Bounds, ElementId, Label};
use alloc::string::String;

/// プロセス直下の定義と、平面上に図示される参照。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataItem {
    Object {
        id: ElementId,
        name: Option<String>,
        explicit_single: bool,
    },
    Reference {
        id: ElementId,
        name: Option<String>,
        /// Some は同じプロセス内の dataObject、None は無指定のストア。
        object: Option<ElementId>,
        bounds: Bounds,
        label: Option<Label>,
    },
}
impl DataItem {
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
