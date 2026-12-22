use alloc::{string::String, sync::Arc};
use flow_domain::ElementId;

/// プロセス宣言の位置、ID、表示名。単一プロセスでも同じ読取結果を使う。
pub(super) struct ProcessStart {
    pub index: usize,
    pub id: Option<Arc<ElementId>>,
    pub name: Option<String>,
    pub explicit_execution: bool,
}
