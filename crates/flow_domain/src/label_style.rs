use crate::ElementId;
use alloc::string::String;

/// 保存元の dc:Font の指定。省略と明示的な false を区別する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelStyle {
    id: ElementId,
    name: Option<String>,
    size: Option<String>,
    flags: [Option<bool>; 4],
}
impl LabelStyle {
    pub fn new(
        id: ElementId,
        name: Option<String>,
        size: Option<String>,
        flags: [Option<bool>; 4],
    ) -> Option<Self> {
        if let Some(value) = size.as_deref()
            && !value.parse::<f64>().is_ok_and(|s| s.is_finite() && s > 0.)
        {
            return None;
        }
        Some(Self {
            id,
            name,
            size,
            flags,
        })
    }
    pub fn id(&self) -> &ElementId {
        &self.id
    }
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub fn size(&self) -> Option<&str> {
        self.size.as_deref()
    }
    pub fn flags(&self) -> [Option<bool>; 4] {
        self.flags
    }
}
