use crate::{Bounds, DiagramRejection as Reject, ElementId};
use alloc::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lane {
    id: ElementId,
    name: String,
    bounds: Bounds,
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
    pub(crate) fn at(&self, bounds: &Bounds) -> Result<Self, Reject> {
        Self::checked(self.id.clone(), &self.name, bounds.clone())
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
            bounds,
        })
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
