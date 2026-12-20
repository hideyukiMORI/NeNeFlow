use crate::{LayoutRejection, Waypoint};
use alloc::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EdgeLayout(Vec<Waypoint>);

impl EdgeLayout {
    pub fn new(points: Vec<Waypoint>) -> Result<Self, LayoutRejection> {
        if points.len() < 2 {
            return Err(LayoutRejection::TooFewPoints);
        }
        Ok(Self(points))
    }

    pub fn points(&self) -> &[Waypoint] {
        &self.0
    }
}
