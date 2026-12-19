/// 検証済みの式本文。空文字も「条件要素がない」とは区別する。
#[derive(Debug, PartialEq, Eq)]
pub enum Condition<'a> {
    Absent,
    Expression(&'a str),
}
