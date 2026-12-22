use alloc::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventExpression {
    pub kind: crate::EventExpressionKind,
    pub id: Option<crate::ElementId>,
    pub formal: bool,
    pub language: Option<String>,
    pub text: String,
}
