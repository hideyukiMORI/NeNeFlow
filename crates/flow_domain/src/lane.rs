use crate::{Bounds, DiagramRejection as Reject, ElementId};
use alloc::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lane {
    id: ElementId,
    name: String,
    bounds: Bounds,
    review_child: bool,
    horizontal: Option<bool>,
    scope: Option<alloc::sync::Arc<ElementId>>,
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
            .with_layout(self.horizontal, self.scope.clone())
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
            review_child: false,
            horizontal: Some(true),
            scope: None,
            bounds,
        })
    }
    pub fn with_horizontal(mut self, explicit: bool) -> Self {
        self.horizontal = explicit.then_some(true);
        self
    }
    pub fn explicit_horizontal(&self) -> bool {
        self.horizontal.is_some()
    }
    pub fn with_layout(
        mut self,
        horizontal: Option<bool>,
        scope: Option<alloc::sync::Arc<ElementId>>,
    ) -> Self {
        self.horizontal = horizontal;
        self.scope = scope;
        self
    }
    pub fn with_review_child(mut self, child: bool) -> Self {
        self.review_child = child;
        self
    }
    pub fn review_child(&self) -> bool {
        self.review_child
    }
    pub fn vertical(&self) -> bool {
        self.horizontal == Some(false)
    }
    pub fn process_scope(&self) -> Option<&ElementId> {
        self.scope.as_deref()
    }
    pub(crate) fn start(&self) -> f64 {
        if self.vertical() {
            self.bounds.origin().x()
        } else {
            self.bounds.origin().y()
        }
    }
    pub(crate) fn extents(&self) -> [f64; 4] {
        let b = &self.bounds;
        let (x, y) = (b.origin().x(), b.origin().y());
        if self.vertical() {
            [x, x + b.width(), y, y + b.height()]
        } else {
            [y, y + b.height(), x, x + b.width()]
        }
    }
    pub(crate) fn precedes(&self, next: &Self) -> bool {
        let a = &self.bounds;
        let b = &next.bounds;
        if self.vertical() {
            (self.review_child != next.review_child || a.origin().y() == b.origin().y())
                && a.origin().y() + a.height() == b.origin().y() + b.height()
                && a.origin().x() + a.width() <= b.origin().x()
        } else if self.review_child || next.review_child {
            (self.review_child != next.review_child || a.origin().x() == b.origin().x())
                && a.origin().x() + a.width() == b.origin().x() + b.width()
                && a.origin().y() < b.origin().y()
                && a.origin().y() + a.height() <= b.origin().y() + 1.
                && a.origin().y() + a.height() < b.origin().y() + b.height()
        } else {
            a.origin().x() == b.origin().x()
                && a.width() == b.width()
                && a.origin().y() + a.height() <= b.origin().y()
        }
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
