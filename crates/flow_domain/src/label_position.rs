use crate::{Bounds, LayoutRejection, Waypoint};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LabelPosition {
    Area(Bounds),
    Point(Waypoint),
}

impl LabelPosition {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Result<Self, LayoutRejection> {
        if width == 0. && height == 0. {
            return Waypoint::new(x, y).map(Self::Point);
        }
        Bounds::new(x, y, width, height).map(Self::Area)
    }

    pub fn dimensions(&self) -> [f64; 4] {
        match self {
            Self::Area(b) => [b.origin().x(), b.origin().y(), b.width(), b.height()],
            Self::Point(pt) => [pt.x(), pt.y(), 0., 0.],
        }
    }

    pub(crate) fn shifted(&self, dx: f64, dy: f64) -> Result<Self, LayoutRejection> {
        match self {
            Self::Area(b) => b.shifted(dx, dy).map(Self::Area),
            Self::Point(pt) => Waypoint::new(pt.x() + dx, pt.y() + dy).map(Self::Point),
        }
    }
}
