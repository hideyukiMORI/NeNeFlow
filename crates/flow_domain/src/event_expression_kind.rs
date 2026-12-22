#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventExpressionKind {
    Date,
    Duration,
    Cycle,
    Condition,
}
