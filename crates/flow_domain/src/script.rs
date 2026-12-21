use alloc::string::String;

/// XML から取得した文字列。実行や外部取得には使用しない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Script {
    pub(crate) format: Option<String>,
    pub(crate) body: Option<String>,
}
