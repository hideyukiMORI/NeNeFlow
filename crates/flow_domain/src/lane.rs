use crate::{Bounds, DiagramRejection as Reject, ElementId};
use alloc::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lane {
    id: ElementId,
    name: String,
    bounds: Bounds,
    explicit_horizontal: bool,
    label: Option<crate::Label>,
}

impl Lane {
    pub fn new(id: ElementId, name: &str, bounds: Bounds) -> Result<Self, Reject> {
        if name.trim().is_empty() {
            return Err(Reject::InvalidLane);
        }
        Self::checked(id, name, bounds)
    }
    pub fn unnamed(id: ElementId, bounds: Bounds) -> Result<Self, Reject> {
        Self::checked(id, "", bounds)
    }
    pub(crate) fn at_y(&self, y: f64) -> Result<Self, Reject> {
        let b = &self.bounds;
        let bounds = Bounds::new(b.origin().x(), y, b.width(), b.height())?;
        let dy = y - b.origin().y();
        let label = self.label.as_ref().map(|l| l.shifted(0., dy)).transpose()?;
        Ok(Self::checked(self.id.clone(), &self.name, bounds)?
            .with_horizontal(self.explicit_horizontal)
            .with_label(label))
    }
    fn checked(id: ElementId, name: &str, bounds: Bounds) -> Result<Self, Reject> {
        if bounds.origin().y() + bounds.height() <= bounds.origin().y()
            || !(bounds.origin().y() + bounds.height()).is_finite()
            || !(bounds.origin().x() + bounds.width()).is_finite()
            || bounds.origin().x() + bounds.width() <= bounds.origin().x()
        {
            return Err(Reject::InvalidLane);
        }
        Ok(Self {
            id,
            name: name.into(),
            label: None,
            explicit_horizontal: true,
            bounds,
        })
    }
    pub fn with_horizontal(mut self, explicit: bool) -> Self {
        self.explicit_horizontal = explicit;
        self
    }
    pub fn explicit_horizontal(&self) -> bool {
        self.explicit_horizontal
    }
    pub fn with_label(mut self, label: Option<crate::Label>) -> Self {
        self.label = label;
        self
    }
    pub fn label(&self) -> Option<&crate::Label> {
        self.label.as_ref()
    }
    pub fn id(&self) -> &ElementId {
        &self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn bounds(&self) -> &Bounds {
        &self.bounds
    }
    pub(crate) fn contains(&self, b: &Bounds) -> bool {
        let x = b.origin().x() + b.width() / 2.;
        let y = b.origin().y() + b.height() / 2.;
        let a = &self.bounds;
        x >= a.origin().x()
            && x < a.origin().x() + a.width()
            && y >= a.origin().y()
            && y < a.origin().y() + a.height()
    }
}
