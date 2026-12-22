#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attachment {
    pub activity: crate::ElementId,
    pub cancel: Option<bool>,
    pub parallel: Option<bool>,
}
