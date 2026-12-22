#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    Pending,
    Name,
    Documentation,
    Annotation,
    Lane,
    Condition,
    ConditionId,
    Immediate,
    Language,
    Source,
    SourceType,
    Target,
    DefaultBranch,
    DocumentOrder,
    OutgoingOrder,
    Layout,
}
