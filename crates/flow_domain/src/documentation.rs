use crate::ElementId;
use alloc::sync::Arc;

/// 一件の BPMN documentation。本文を解釈しない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Documentation {
    pub id: Option<ElementId>,
    pub explicit_plain: bool,
    pub text: Arc<str>,
}
