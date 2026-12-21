use crate::ElementId;
use alloc::string::String;

/// 入力文書の標準属性。値がない場合と明示された空文字を区別する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Definitions {
    id: Option<ElementId>,
    name: Option<String>,
    exporter: Option<String>,
    version: Option<String>,
    platform: Option<String>,
    platform_version: Option<String>,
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
            platform: None,
            platform_version: None,
        }
    }
    pub fn with_execution_platform(
        mut self,
        platform: Option<String>,
        version: Option<String>,
    ) -> Self {
        self.platform = platform;
        self.platform_version = version;
        self
    }
    pub fn execution_platform(&self) -> Option<&str> {
        self.platform.as_deref()
    }
    pub fn execution_platform_version(&self) -> Option<&str> {
        self.platform_version.as_deref()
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
