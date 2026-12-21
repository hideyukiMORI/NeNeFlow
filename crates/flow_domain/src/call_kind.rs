#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallKind {
    Unspecified,
    Process,
    Task,
    UserTask,
}
