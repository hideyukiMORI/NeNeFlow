#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundaryEvent {
    Unknown,
    Signal,
    Message,
    Timer,
    Escalation,
}
