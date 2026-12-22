/// XML 上の実行指定。エンジンで実行できるかどうかは判定しない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionFlag {
    Enabled,
    NotEnabled,
    Invalid,
}
