use crate::{Bounds, ElementId};
use alloc::string::String;

/// 単一の編集対象プロセスを指す明示的な参加者。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Participant {
    pub collaboration: ElementId,
    pub before_process: bool,
    pub id: ElementId,
    pub name: Option<String>,
    pub bounds: Bounds,
    /// None は属性省略、Some(false) は縦向き指定。
    pub horizontal: Option<bool>,
    pub label: Option<crate::Label>,
}
