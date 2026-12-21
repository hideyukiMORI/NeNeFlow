use crate::{Bounds, ElementId, LayoutRejection};

/// BPMNLabel の存在と、任意の位置・書式・識別子を分けて保持する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Label {
    pub id: Option<ElementId>,
    pub bounds: Option<Bounds>,
    pub style: Option<ElementId>,
}
impl Label {
    pub fn positioned(bounds: Bounds) -> Self {
        Self {
            id: None,
            bounds: Some(bounds),
            style: None,
        }
    }
    pub(crate) fn shifted(&self, dx: f64, dy: f64) -> Result<Self, LayoutRejection> {
        let bounds = self
            .bounds
            .as_ref()
            .map(|b| b.shifted(dx, dy))
            .transpose()?;
        Ok(Self {
            bounds,
            ..self.clone()
        })
    }
}
