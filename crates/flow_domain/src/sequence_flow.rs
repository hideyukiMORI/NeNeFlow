use crate::{Condition, ElementId, Expression, FlowSource};

#[derive(Debug, PartialEq, Eq)]
pub struct SequenceFlow {
    id: ElementId,
    source: FlowSource,
    target: ElementId,
    expression: Option<Expression>,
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
        }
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
