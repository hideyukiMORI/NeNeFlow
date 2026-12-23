use crate::ElementId;

/// 一つの集合から見た指定。対応先は逆方向の集合の宣言位置（0始まり）。
#[derive(Debug, Clone, Copy)]
pub enum IoSetChange<'a> {
    Add(Option<&'a str>),
    Rename(Option<&'a str>),
    Remove,
    Parameter(Option<&'a str>),
    Member(&'a ElementId, bool),
    Optional(&'a ElementId, bool),
    WhileExecuting(&'a ElementId, bool),
    Counterpart(usize, bool),
}
