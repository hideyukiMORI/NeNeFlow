use crate::{ElementId, Lane};
use alloc::string::String;

/// 子レーン集合を持ち、自身は工程の直接の所属先にならない外枠。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaneParent {
    pub lane: Lane,
    pub child_set: Option<ElementId>,
    pub child_name: Option<String>,
}
impl LaneParent {
    pub fn encloses(&self, children: &[Lane]) -> bool {
        if self.lane.vertical() {
            return self.encloses_columns(children);
        }
        let (Some(first), Some(last)) = (children.first(), children.last()) else {
            return false;
        };
        let outer = self.lane.bounds();
        let top = first.bounds();
        let bottom = last.bounds();
        top.origin().x() > outer.origin().x()
            && top.origin().x() + top.width() == outer.origin().x() + outer.width()
            && top.origin().y() == outer.origin().y()
            && bottom.origin().y() + bottom.height() == outer.origin().y() + outer.height()
    }

    fn encloses_columns(&self, lanes: &[Lane]) -> bool {
        let outer = self.lane.bounds();
        let left = outer.origin().x();
        let right = left + outer.width();
        let top = outer.origin().y();
        let bottom = top + outer.height();
        let Some(height) = self.column_header(lanes) else {
            return false;
        };
        let mut edge = left;
        for lane in lanes {
            let b = lane.bounds();
            if !lane.vertical()
                || lane.process_scope() != self.lane.process_scope()
                || b.origin().y() + b.height() != bottom
            {
                return false;
            }
            let x = b.origin().x();
            if lane.child_column() {
                if x != edge || b.origin().y() - top != height {
                    return false;
                }
                edge = x + b.width();
            } else if b.origin().y() != top || (x < right && x + b.width() > left) {
                return false;
            }
        }
        height > 0. && edge == right
    }

    pub fn column_header(&self, lanes: &[Lane]) -> Option<f64> {
        let first = lanes.iter().find(|l| l.child_column())?;
        Some(first.bounds().origin().y() - self.lane.bounds().origin().y())
    }
}
