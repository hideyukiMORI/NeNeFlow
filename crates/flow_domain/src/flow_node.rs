use crate::{ElementId, NodeKind};
use alloc::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowNode {
    id: ElementId,
    kind: NodeKind,
    name: Option<String>,
    bounds: Option<crate::Bounds>,
}

impl FlowNode {
    pub fn new(id: ElementId, kind: NodeKind, name: Option<String>) -> Self {
        Self {
            id,
            kind,
            name,
            bounds: None,
        }
    }
    pub fn with_bounds(mut self, bounds: crate::Bounds) -> Self {
        self.bounds = Some(bounds);
        self
    }
    pub fn bounds(&self) -> Option<&crate::Bounds> {
        self.bounds.as_ref()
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
