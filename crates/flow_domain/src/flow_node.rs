use crate::{ElementId, NodeKind};
use alloc::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowNode {
    id: ElementId,
    parent: Option<ElementId>,
    label: Option<crate::Bounds>,
    style: Option<ElementId>,
    collapsed: bool,
    marker: bool,
    kind: NodeKind,
    name: Option<String>,
    bounds: Option<crate::Bounds>,
}

impl FlowNode {
    pub fn new(id: ElementId, kind: NodeKind, name: Option<String>) -> Self {
        Self {
            id,
            parent: None,
            label: None,
            style: None,
            collapsed: false,
            marker: false,
            kind,
            name,
            bounds: None,
        }
    }
    pub fn with_explicit_marker(mut self, marker: bool) -> Self {
        self.marker = marker && self.kind == NodeKind::Exclusive;
        self
    }
    pub fn explicit_marker(&self) -> bool {
        self.marker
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
        if self.kind.is_task() && name.is_none_or(|text| text.trim().is_empty()) {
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
    pub fn label_style(&self) -> Option<&ElementId> {
        self.style.as_ref()
    }
    pub fn with_label_style(mut self, style: Option<ElementId>) -> Self {
        self.style = style;
        self
    }
    pub fn label_bounds(&self) -> Option<&crate::Bounds> {
        self.label.as_ref()
    }
    pub fn with_label_bounds(mut self, label: Option<crate::Bounds>) -> Self {
        self.label = label;
        self
    }
    pub(crate) fn move_to(&mut self, b: crate::Bounds) -> Result<(), crate::LayoutRejection> {
        if let (Some(old), Some(label)) = (&self.bounds, &self.label) {
            self.label = Some(label.shifted(
                b.origin().x() - old.origin().x(),
                b.origin().y() - old.origin().y(),
            )?);
        }
        self.set_bounds(b);
        Ok(())
    }
    pub fn parent(&self) -> Option<&ElementId> {
        self.parent.as_ref()
    }
    pub fn with_parent(mut self, parent: Option<ElementId>) -> Self {
        self.parent = parent;
        self
    }
    pub fn collapsed(&self) -> bool {
        self.collapsed
    }
    pub fn with_collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = self.kind == NodeKind::SubProcess && collapsed;
        self
    }
    pub(crate) fn contains_child(&self, b: &crate::Bounds) -> bool {
        self.bounds().is_some_and(|a| {
            b.origin().x() >= a.origin().x()
                && b.origin().y() >= a.origin().y()
                && b.origin().x() + b.width() <= a.origin().x() + a.width()
                && b.origin().y() + b.height() <= a.origin().y() + a.height()
        })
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
