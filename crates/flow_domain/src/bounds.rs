use crate::{LayoutRejection, Waypoint};

#[derive(Debug, Clone, PartialEq)]
pub struct Bounds {
    origin: Waypoint,
    width: f64,
    height: f64,
}

// 有限座標と正の有限寸法からのみ生成する。
impl Eq for Bounds {}

impl Bounds {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Result<Self, LayoutRejection> {
        let origin = Waypoint::new(x, y)?;
        if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
            return Err(LayoutRejection::InvalidSize);
        }
        Ok(Self {
            origin,
            width,
            height,
        })
    }
    pub(crate) fn shifted(&self, dx: f64, dy: f64) -> Result<Self, LayoutRejection> {
        Self::new(
            self.origin.x() + dx,
            self.origin.y() + dy,
            self.width,
            self.height,
        )
    }
    pub fn center(&self) -> (f64, f64) {
        (
            self.origin.x() + self.width * 0.5,
            self.origin.y() + self.height * 0.5,
        )
    }
    pub(crate) fn overlaps(&self, other: &Self) -> bool {
        self.origin.x() + self.width > other.origin.x()
            && other.origin.x() + other.width > self.origin.x()
            && self.origin.y() + self.height > other.origin.y()
            && other.origin.y() + other.height > self.origin.y()
    }
    pub fn origin(&self) -> &Waypoint {
        &self.origin
    }
    pub fn width(&self) -> f64 {
        self.width
    }
    pub fn height(&self) -> f64 {
        self.height
    }
}
