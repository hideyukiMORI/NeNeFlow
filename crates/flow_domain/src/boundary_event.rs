#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundaryEvent {
    Unknown,
    Message,
    Timer,
    Escalation,
}
