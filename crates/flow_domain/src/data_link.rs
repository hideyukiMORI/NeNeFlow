use crate::{EdgeLayout, ElementId};

/// 閲覧用のデータ関連。折れ点は入力ならデータから、出力ならタスクから始まる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataLink {
    pub id: ElementId,
    pub task: ElementId,
    pub data: ElementId,
    pub input: bool,
    pub layout: EdgeLayout,
}
