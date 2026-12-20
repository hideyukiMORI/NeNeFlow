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
        self.set_bounds(bounds);
        self
    }
    pub fn placed(
        id: ElementId,
        kind: NodeKind,
        name: Option<&str>,
        bounds: crate::Bounds,
    ) -> Result<Self, crate::DiagramRejection> {
        let mut node = Self::new(id, kind, None).with_bounds(bounds);
        node.set_name(name)?;
        Ok(node)
    }

    pub(crate) fn set_name(&mut self, name: Option<&str>) -> Result<(), crate::DiagramRejection> {
        self.check_name(name)?;
        self.name = name.map(Into::into);
        Ok(())
    }

    pub(crate) fn check_name(&self, name: Option<&str>) -> Result<(), crate::DiagramRejection> {
        if self.kind == NodeKind::Task && name.is_none_or(|text| text.trim().is_empty()) {
            return Err(crate::DiagramRejection::TaskNameRequired);
        }
        Ok(())
    }

    pub(crate) fn set_bounds(&mut self, bounds: crate::Bounds) {
        self.bounds = Some(bounds);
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
