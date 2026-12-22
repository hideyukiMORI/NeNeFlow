use alloc::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimerExpression {
    pub kind: crate::TimerKind,
    pub id: Option<crate::ElementId>,
    pub formal: bool,
    pub language: Option<String>,
    pub text: String,
}
