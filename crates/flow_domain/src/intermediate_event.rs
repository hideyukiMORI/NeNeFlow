#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntermediateEvent {
    Catch,
    Throw,
    MessageCatch,
    MessageThrow,
}

impl IntermediateEvent {
    pub fn catching(self) -> bool {
        match self {
            Self::Catch | Self::MessageCatch => true,
            Self::Throw | Self::MessageThrow => false,
        }
    }
    pub fn message(self) -> bool {
        match self {
            Self::Catch | Self::Throw => false,
            Self::MessageCatch | Self::MessageThrow => true,
        }
    }
}
