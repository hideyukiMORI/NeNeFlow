use crate::ElementId;
use alloc::string::String;

/// データ関連の受渡先となるタスク内の項目。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataProperty {
    pub id: ElementId,
    pub name: Option<String>,
    pub subject: Option<ElementId>,
    pub state: Option<crate::DataState>,
}
