use crate::ElementId;
use alloc::string::String;

/// データ項目に明示された状態。空要素と状態の省略を区別する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataState {
    pub id: Option<ElementId>,
    pub name: Option<String>,
}
