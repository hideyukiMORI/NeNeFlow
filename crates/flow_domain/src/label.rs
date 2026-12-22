use crate::{Bounds, ElementId, LabelPosition, LayoutRejection};

/// BPMNLabel の存在と、任意の位置・書式・識別子を分けて保持する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Label {
    pub id: Option<ElementId>,
    pub position: Option<LabelPosition>,
    pub style: Option<ElementId>,
}
impl Label {
    pub fn positioned(bounds: Bounds) -> Self {
        Self {
            id: None,
            position: Some(LabelPosition::Area(bounds)),
            style: None,
        }
    }
    pub fn bounds(&self) -> Option<&Bounds> {
        match &self.position {
            Some(LabelPosition::Area(b)) => Some(b),
            Some(LabelPosition::Point(_)) | None => None,
        }
    }
    pub(crate) fn shifted(&self, dx: f64, dy: f64) -> Result<Self, LayoutRejection> {
        let position = self
            .position
            .as_ref()
            .map(|b| b.shifted(dx, dy))
            .transpose()?;
        Ok(Self {
            position,
            ..self.clone()
        })
    }
}
