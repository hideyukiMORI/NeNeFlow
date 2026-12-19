use crate::{ElementId, SequenceFlow};
use alloc::{string::String, vec::Vec};

#[derive(Debug, PartialEq, Eq)]
pub struct Process {
    id: Option<ElementId>,
    expression_language: Option<String>,
    flows: Vec<SequenceFlow>,
}

impl Process {
    pub fn new(
        id: Option<ElementId>,
        expression_language: Option<String>,
        flows: Vec<SequenceFlow>,
    ) -> Self {
        Self {
            id,
            expression_language,
            flows,
        }
    }

    pub fn id(&self) -> Option<&ElementId> {
        self.id.as_ref()
    }
    pub fn expression_language(&self) -> Option<&str> {
        self.expression_language.as_deref()
    }
    pub fn flows(&self) -> &[SequenceFlow] {
        &self.flows
    }
}
