#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopKind {
    Standard { test_before: Option<bool> },
    MultiInstance { sequential: Option<bool> },
}

impl LoopKind {
    pub fn marker(self) -> crate::LoopMarker {
        match self {
            Self::Standard { .. } => crate::LoopMarker::Standard,
            Self::MultiInstance {
                sequential: Some(true),
            } => crate::LoopMarker::Sequential,
            Self::MultiInstance {
                sequential: Some(false) | None,
            } => crate::LoopMarker::Parallel,
        }
    }
}
