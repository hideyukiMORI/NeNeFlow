#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    Pending,
    Name,
    Condition,
    Language,
    Source,
    SourceType,
    Target,
    DefaultBranch,
    DocumentOrder,
    OutgoingOrder,
    Layout,
}
