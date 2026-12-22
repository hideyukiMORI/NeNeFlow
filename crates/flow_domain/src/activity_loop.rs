use crate::{ElementId, LoopKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityLoop {
    pub id: Option<ElementId>,
    pub kind: LoopKind,
}
