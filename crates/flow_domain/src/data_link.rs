use crate::{EdgeLayout, ElementId};

/// 閲覧用のデータ関連。折れ点は入力ならデータから、出力ならタスクから始まる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataLink {
    pub id: ElementId,
    pub task: ElementId,
    pub data: ElementId,
    /// 入力なら受取先、出力なら送出元の工程内項目。省略を推測で補わない。
    pub slot: Option<ElementId>,
    pub input: bool,
    pub shape_refs: (bool, bool),
    pub layout: EdgeLayout,
}
