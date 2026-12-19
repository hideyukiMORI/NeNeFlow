use crate::{Condition, ElementId, Expression};

#[derive(Debug, PartialEq, Eq)]
pub struct SequenceFlow {
    id: ElementId,
    source: ElementId,
    target: ElementId,
    expression: Option<Expression>,
}

impl SequenceFlow {
    pub fn new(
        id: ElementId,
        source: ElementId,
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
