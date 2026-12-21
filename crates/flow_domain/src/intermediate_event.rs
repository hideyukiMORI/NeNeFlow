#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntermediateEvent {
    Catch,
    Throw,
    TimerCatch,
    MessageCatch,
    MessageThrow,
    EscalationThrow,
}

impl IntermediateEvent {
    pub fn catching(self) -> bool {
        match self {
            Self::Catch | Self::TimerCatch | Self::MessageCatch => true,
            Self::Throw | Self::EscalationThrow | Self::MessageThrow => false,
        }
    }
}
