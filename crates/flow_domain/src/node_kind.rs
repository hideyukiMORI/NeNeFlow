#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Start,
    End,
    Task,
    Exclusive,
}

impl NodeKind {
    pub fn initial_bounds(self, x: f64, y: f64) -> Result<crate::Bounds, crate::LayoutRejection> {
        match self {
            Self::Start | Self::End => crate::Bounds::new(x, y, 36., 36.),
            Self::Exclusive => crate::Bounds::new(x, y, 64., 64.),
            Self::Task => crate::Bounds::new(x, y, 138., 76.),
        }
    }
    pub fn can_start_flow(self) -> bool {
        match self {
            Self::Start | Self::Task | Self::Exclusive => true,
            Self::End => false,
        }
    }

    pub fn can_end_flow(self) -> bool {
        match self {
            Self::End | Self::Task | Self::Exclusive => true,
            Self::Start => false,
        }
    }
}
