/// subProcess の triggeredByEvent。省略と明示 false は出力時のみ区別する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubprocessTrigger {
    Implicit,
    Normal,
    Event,
    Invalid,
}

impl SubprocessTrigger {
    pub fn event_triggered(self) -> Option<bool> {
        match self {
            Self::Implicit | Self::Normal => Some(false),
            Self::Event => Some(true),
            Self::Invalid => None,
        }
    }
}
