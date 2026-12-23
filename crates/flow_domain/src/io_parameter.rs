use crate::ElementId;
use alloc::string::String;

/// タスクが宣言する dataInput または dataOutput。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IoParameter {
    pub id: ElementId,
    pub name: Option<String>,
    pub collection: Option<bool>,
    pub state: Option<crate::DataState>,
}
