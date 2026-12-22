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
        if self.lane.vertical() || children.iter().any(Lane::review_child) {
            return self.encloses_review_lanes(children);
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

    fn encloses_review_lanes(&self, lanes: &[Lane]) -> bool {
        let [start, end, head, tail] = self.lane.extents();
        let Some(size) = self.review_header(lanes) else {
            return false;
        };
        let overlap = if self.lane.vertical() { 0. } else { 1. };
        let mut edge = None;
        for lane in lanes {
            let [a, b, h, t] = lane.extents();
            if lane.vertical() != self.lane.vertical()
                || lane.process_scope() != self.lane.process_scope()
                || t != tail
            {
                return false;
            }
            if lane.review_child() {
                let aligned = edge.map_or(a == start, |prev: f64| a <= prev && prev - a <= overlap);
                if !aligned || h - head != size {
                    return false;
                }
                edge = Some(b);
            } else if h != head || (a < end - overlap && b > start + overlap) {
                return false;
            }
        }
        size > 0. && edge == Some(end)
    }

    pub fn review_header(&self, lanes: &[Lane]) -> Option<f64> {
        let first = lanes.iter().find(|l| l.review_child())?;
        Some(first.extents()[2] - self.lane.extents()[2])
    }
}
