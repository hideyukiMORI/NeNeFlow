use crate::ElementId;
use alloc::{string::String, vec::Vec};

/// 一つの入出力集合。メンバーは同じタスク内の項目を参照する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IoSet {
    pub id: Option<ElementId>,
    pub name: Option<String>,
    pub members: Vec<ElementId>,
    pub optional: Vec<ElementId>,
    pub while_executing: Vec<ElementId>,
    pub counterparts: Vec<ElementId>,
}

impl IoSet {
    pub fn new(id: Option<ElementId>, name: Option<String>) -> Self {
        Self {
            id,
            name,
            members: Vec::new(),
            optional: Vec::new(),
            while_executing: Vec::new(),
            counterparts: Vec::new(),
        }
    }

    pub(crate) fn detach(&mut self, id: &ElementId) {
        self.members.retain(|key| key != id);
        self.optional.retain(|key| key != id);
        self.while_executing.retain(|key| key != id);
    }
}
