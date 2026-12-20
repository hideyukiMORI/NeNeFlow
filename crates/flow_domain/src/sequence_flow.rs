use crate::{Condition, ElementId, Expression, FlowSource};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequenceFlow {
    id: ElementId,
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
            source,
            target,
            expression,
            name: None,
            layout: None,
        }
    }

    pub fn with_name(mut self, name: Option<alloc::string::String>) -> Self {
        self.name = name;
        self
    }
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub fn with_layout(mut self, layout: crate::EdgeLayout) -> Self {
        self.layout = Some(layout);
        self
    }
    pub fn layout(&self) -> Option<&crate::EdgeLayout> {
        self.layout.as_ref()
    }
    pub fn id(&self) -> &ElementId {
        &self.id
    }
    pub fn source(&self) -> &ElementId {
        self.source.id()
    }
    pub fn origin(&self) -> &FlowSource {
        &self.source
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
