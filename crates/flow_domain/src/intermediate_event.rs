#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntermediateEvent {
    Catch,
    Throw,
    TimerCatch,
    SignalCatch,
    SignalThrow,
    MessageCatch,
    MessageThrow,
    EscalationThrow,
}

impl IntermediateEvent {
    pub fn catching(self) -> bool {
        match self {
            Self::SignalCatch | Self::Catch | Self::TimerCatch | Self::MessageCatch => true,
            Self::SignalThrow | Self::Throw | Self::EscalationThrow | Self::MessageThrow => false,
        }
    }
}
