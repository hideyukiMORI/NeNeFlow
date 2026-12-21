#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundaryEvent {
    Unknown,
    Error,
    Signal,
    Message,
    Timer,
    Escalation,
}
