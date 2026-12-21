use crate::ElementId;
use alloc::string::String;

/// 入力文書の標準属性。値がない場合と明示された空文字を区別する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Definitions {
    id: Option<ElementId>,
    name: Option<String>,
    exporter: Option<String>,
    version: Option<String>,
}
impl Definitions {
    pub fn new(
        id: Option<ElementId>,
        name: Option<String>,
        exporter: Option<String>,
        version: Option<String>,
    ) -> Self {
        Self {
            id,
            name,
            exporter,
            version,
        }
    }
    pub fn id(&self) -> Option<&ElementId> {
        self.id.as_ref()
    }
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub fn exporter(&self) -> Option<&str> {
        self.exporter.as_deref()
    }
    pub fn exporter_version(&self) -> Option<&str> {
        self.version.as_deref()
    }
}
