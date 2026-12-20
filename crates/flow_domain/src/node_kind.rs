#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Start,
    End,
    Task,
    Exclusive,
}

impl NodeKind {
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
