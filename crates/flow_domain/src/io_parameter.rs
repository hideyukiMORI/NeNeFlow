use crate::ElementId;
use alloc::string::String;

/// タスクが宣言する dataInput または dataOutput。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IoParameter {
    pub id: ElementId,
    pub name: Option<String>,
    pub subject: Option<ElementId>,
    pub collection: Option<bool>,
    pub state: Option<crate::DataState>,
}

impl IoParameter {
    pub(crate) fn new(id: ElementId, name: Option<&str>) -> Self {
        Self {
            id,
            name: name.map(Into::into),
            collection: None,
            subject: None,
            state: None,
        }
    }
}
