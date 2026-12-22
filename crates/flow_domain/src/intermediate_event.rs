#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntermediateEvent {
    Catch,
    Throw,
    LinkCatch,
    LinkThrow,
    ConditionalCatch,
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
            Self::SignalCatch
            | Self::Catch
            | Self::LinkCatch
            | Self::ConditionalCatch
            | Self::TimerCatch
            | Self::MessageCatch => true,
            Self::LinkThrow
            | Self::SignalThrow
            | Self::Throw
            | Self::EscalationThrow
            | Self::MessageThrow => false,
        }
    }
}
