use alloc::string::String;

/// 図面に付いた属性。解像度の表記はそのまま保持し表示倍率には使わない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagramInfo {
    name: Option<String>,
    documentation: Option<String>,
    resolution: Option<String>,
}
impl DiagramInfo {
    pub fn new(
        name: Option<String>,
        documentation: Option<String>,
        resolution: Option<String>,
    ) -> Option<Self> {
        if let Some(value) = &resolution
            && !value
                .trim()
                .parse::<f64>()
                .is_ok_and(|n| n.is_finite() && n > 0.)
        {
            return None;
        }
        Some(Self {
            name,
            documentation,
            resolution,
        })
    }
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub fn documentation(&self) -> Option<&str> {
        self.documentation.as_deref()
    }
    pub fn resolution(&self) -> Option<&str> {
        self.resolution.as_deref()
    }
    pub(crate) fn is_empty(&self) -> bool {
        self.name.is_none() && self.documentation.is_none() && self.resolution.is_none()
    }
}
