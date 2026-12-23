use crate::ElementId;

/// input が真ならデータ参照から入力項目へ、偽なら出力項目からデータ参照へ結ぶ。
#[derive(Debug, Clone, Copy)]
pub struct DataConnection<'a> {
    pub task: &'a ElementId,
    pub slot: &'a ElementId,
    pub data: &'a ElementId,
    pub input: bool,
}
