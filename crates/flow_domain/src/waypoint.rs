use crate::LayoutRejection;

#[derive(Debug, Clone, PartialEq)]
pub struct Waypoint {
    x: f64,
    y: f64,
}

// 生成時に NaN を除外しているため反射律を満たす。
impl Eq for Waypoint {}

impl Waypoint {
    pub fn new(x: f64, y: f64) -> Result<Self, LayoutRejection> {
        if !x.is_finite() || !y.is_finite() {
            return Err(LayoutRejection::NonFinite);
        }
        Ok(Self { x, y })
    }

    pub fn x(&self) -> f64 {
        self.x
    }
    pub fn y(&self) -> f64 {
        self.y
    }
}
