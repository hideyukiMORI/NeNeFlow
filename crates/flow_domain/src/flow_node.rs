use crate::{ElementId, NodeKind};
use alloc::string::String;

#[derive(Debug, PartialEq, Eq)]
pub struct FlowNode {
    id: ElementId,
    kind: NodeKind,
    name: Option<String>,
}

impl FlowNode {
    pub fn new(id: ElementId, kind: NodeKind, name: Option<String>) -> Self {
        Self { id, kind, name }
    }
    pub fn id(&self) -> &ElementId {
        &self.id
    }
    pub fn kind(&self) -> NodeKind {
        self.kind
    }
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
}
