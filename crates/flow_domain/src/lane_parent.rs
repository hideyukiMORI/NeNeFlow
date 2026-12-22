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
}
