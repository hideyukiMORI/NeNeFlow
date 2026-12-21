use crate::{Condition, ElementId, Expression, FlowSource};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequenceFlow {
    id: ElementId,
    parent: Option<ElementId>,
    label: Option<crate::Label>,
    message: bool,
    message_ref: Option<ElementId>,
    immediate: Option<bool>,
    condition_id: Option<ElementId>,
    source_shape: bool,
    target_shape: bool,
    source: FlowSource,
    target: ElementId,
    expression: Option<Expression>,
    name: Option<alloc::string::String>,
    layout: Option<crate::EdgeLayout>,
}

impl SequenceFlow {
    pub fn new(
        id: ElementId,
        source: FlowSource,
        target: ElementId,
        expression: Option<Expression>,
    ) -> Self {
        Self {
            id,
            parent: None,
            label: None,
            message: false,
            message_ref: None,
            immediate: None,
            condition_id: None,
            source_shape: false,
            target_shape: false,
            source,
            target,
            expression,
            name: None,
            layout: None,
        }
    }

    pub fn with_shape_refs(mut self, source: bool, target: bool) -> Self {
        self.source_shape = source;
        self.target_shape = target;
        self
    }
    pub fn shape_refs(&self) -> (Option<&ElementId>, Option<&ElementId>) {
        (
            self.source_shape.then_some(self.source()),
            self.target_shape.then_some(self.target()),
        )
    }
    pub fn immediate(&self) -> Option<bool> {
        self.immediate
    }
    pub fn condition_id(&self) -> Option<&ElementId> {
        self.condition_id.as_ref()
    }
    pub fn with_sequence_attributes(
        mut self,
        immediate: Option<bool>,
        condition_id: Option<ElementId>,
    ) -> Self {
        if !self.message {
            self.immediate = immediate;
            if self.expression.is_some() {
                self.condition_id = condition_id;
            }
        }
        self
    }
    pub fn is_message(&self) -> bool {
        self.message
    }
    pub fn message_ref(&self) -> Option<&ElementId> {
        self.message_ref.as_ref()
    }
    pub fn as_message(mut self, reference: Option<ElementId>) -> Self {
        self.message = true;
        self.message_ref = reference;
        self.immediate = None;
        self.condition_id = None;
        self
    }
    pub fn with_name(mut self, name: Option<alloc::string::String>) -> Self {
        self.set_name(name);
        self
    }
    pub(crate) fn set_name(&mut self, name: Option<alloc::string::String>) {
        self.name = name;
    }
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub fn with_layout(mut self, layout: crate::EdgeLayout) -> Self {
        self.set_layout(layout);
        self
    }
    pub fn layout(&self) -> Option<&crate::EdgeLayout> {
        self.layout.as_ref()
    }
    pub fn label(&self) -> Option<&crate::Label> {
        self.label.as_ref()
    }
    pub fn with_label(mut self, label: Option<crate::Label>) -> Self {
        self.label = label;
        self
    }
    pub fn label_style(&self) -> Option<&ElementId> {
        self.label()?.style.as_ref()
    }
    pub fn label_bounds(&self) -> Option<&crate::Bounds> {
        self.label()?.bounds()
    }
    pub fn with_label_bounds(mut self, bounds: Option<crate::Bounds>) -> Self {
        if let Some(label) = &mut self.label {
            label.position = bounds.map(crate::LabelPosition::Area);
        } else {
            self.label = bounds.map(crate::Label::positioned);
        }
        self
    }
    pub(crate) fn shift_label(&mut self, dx: f64, dy: f64) -> Result<(), crate::LayoutRejection> {
        if let Some(label) = &self.label {
            self.label = Some(label.shifted(dx, dy)?);
        }
        Ok(())
    }
    pub fn parent(&self) -> Option<&ElementId> {
        self.parent.as_ref()
    }
    pub fn with_parent(mut self, parent: Option<ElementId>) -> Self {
        self.parent = parent;
        self
    }
    pub fn id(&self) -> &ElementId {
        &self.id
    }
    pub(crate) fn set_origin(&mut self, source: FlowSource) {
        self.source = source;
    }

    pub(crate) fn set_role(&mut self, role: crate::BranchRole) {
        match &mut self.source {
            FlowSource::Node(id) | FlowSource::ActivityDefault(id) => {
                self.source = match role {
                    crate::BranchRole::Regular => FlowSource::Node(id.clone()),
                    crate::BranchRole::Default => FlowSource::ActivityDefault(id.clone()),
                };
            }
            FlowSource::Branch { role: previous, .. } => {
                *previous = role;
            }
        }
    }

    pub(crate) fn set_outgoing(
        &mut self,
        rank: core::num::NonZeroUsize,
    ) -> Result<(), crate::DiagramRejection> {
        match &mut self.source {
            FlowSource::Node(_) | FlowSource::ActivityDefault(_) => {
                Err(crate::DiagramRejection::InvalidOutgoing)
            }
            FlowSource::Branch { outgoing, .. } => {
                *outgoing = Some(rank);
                Ok(())
            }
        }
    }

    pub(crate) fn set_target(&mut self, target: ElementId) {
        self.target = target;
    }

    pub(crate) fn set_expression(&mut self, expression: Option<Expression>) {
        if expression.is_none() {
            self.condition_id = None;
        }
        self.expression = expression;
    }

    pub(crate) fn set_layout(&mut self, layout: crate::EdgeLayout) {
        self.layout = Some(layout);
    }

    pub fn source(&self) -> &ElementId {
        self.source.id()
    }
    pub fn origin(&self) -> &FlowSource {
        &self.source
    }
    pub fn is_default(&self) -> bool {
        self.origin().is_default()
    }
    pub fn target(&self) -> &ElementId {
        &self.target
    }
    pub fn condition(&self) -> Condition<'_> {
        match &self.expression {
            Some(value) => Condition::Expression(value.text()),
            None => Condition::Absent,
        }
    }
    pub fn language(&self) -> Option<&str> {
        self.expression.as_ref().and_then(Expression::language)
    }
}
