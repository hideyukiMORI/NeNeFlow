use crate::{ElementId, SequenceFlow};
use alloc::{string::String, vec::Vec};

#[derive(Debug, PartialEq, Eq)]
pub struct Process {
    id: Option<ElementId>,
    expression_language: Option<String>,
    flows: Vec<SequenceFlow>,
    nodes: Vec<crate::FlowNode>,
    model: usize,
    extensions: usize,
    diagram: usize,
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
            nodes: Vec::new(),
            model: 0,
            extensions: 0,
            diagram: 0,
        }
    }

    pub fn with_unsupported(mut self, model: usize, extensions: usize, diagram: usize) -> Self {
        self.model = model;
        self.extensions = extensions;
        self.diagram = diagram;
        self
    }

    pub fn with_nodes(mut self, nodes: Vec<crate::FlowNode>) -> Self {
        self.nodes = nodes;
        self
    }
    pub fn nodes(&self) -> &[crate::FlowNode] {
        &self.nodes
    }

    pub fn limits(&self) -> crate::ComparisonLimits {
        let opaque = self
            .flows
            .iter()
            .filter(|flow| matches!(flow.condition(), crate::Condition::Expression(_)))
            .count();
        crate::ComparisonLimits::new(self.model, self.extensions, self.diagram, opaque)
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
