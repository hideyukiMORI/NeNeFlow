use crate::ElementId;
use alloc::{string::String, vec::Vec};

/// 一つの入出力集合。メンバーは同じタスク内の項目を参照する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IoSet {
    pub id: Option<ElementId>,
    pub name: Option<String>,
    pub members: Vec<ElementId>,
}
