use crate::{Bounds, EdgeLayout, ElementId};
use alloc::string::String;

/// 工程の入出力、到達性、レーン所属には参加しない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Artifact {
    Group {
        id: ElementId,
        bounds: Bounds,
        value: Option<ElementId>,
        label: Option<crate::Label>,
    },
    Annotation {
        parent: Option<ElementId>,
        id: ElementId,
        bounds: Bounds,
        text: Option<String>,
        explicit_plain: bool,
    },
    Association {
        parent: Option<ElementId>,
        id: ElementId,
        source: ElementId,
        target: ElementId,
        layout: EdgeLayout,
        explicit_none: bool,
        shape_refs: (bool, bool),
    },
}

impl Artifact {
    pub const NOTE_SIZE: (f64, f64) = (200., 86.);
    pub const NOTE_MIN: (f64, f64) = (72., 36.);
    pub fn id(&self) -> &ElementId {
        match self {
            Self::Group { id, .. } | Self::Annotation { id, .. } | Self::Association { id, .. } => {
                id
            }
        }
    }

    pub fn parent(&self) -> Option<&ElementId> {
        match self {
            Self::Group { .. } => None,
            Self::Annotation { parent, .. } | Self::Association { parent, .. } => parent.as_ref(),
        }
    }

    pub fn bounds(&self) -> Option<&Bounds> {
        match self {
            Self::Group { bounds, .. } | Self::Annotation { bounds, .. } => Some(bounds),
            Self::Association { .. } => None,
        }
    }

    pub fn label(&self) -> Option<&crate::Label> {
        match self {
            Self::Group { label, .. } => label.as_ref(),
            Self::Association { .. } | Self::Annotation { .. } => None,
        }
    }

    pub fn layout(&self) -> Option<&EdgeLayout> {
        match self {
            Self::Group { .. } | Self::Annotation { .. } => None,
            Self::Association { layout, .. } => Some(layout),
        }
    }
}
