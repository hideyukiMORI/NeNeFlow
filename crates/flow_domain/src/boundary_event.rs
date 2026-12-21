#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundaryEvent {
    Unknown,
    Error,
    Signal,
    Message,
    Conditional,
    Timer,
    Escalation,
}
