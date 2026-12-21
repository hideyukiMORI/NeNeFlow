#[derive(Debug, PartialEq, Eq)]
pub struct ComparisonLimits {
    model: usize,
    extensions: usize,
    diagram: usize,
    opaque: usize,
}

impl ComparisonLimits {
    pub fn new(model: usize, extensions: usize, diagram: usize, opaque: usize) -> Self {
        Self {
            model,
            extensions,
            diagram,
            opaque,
        }
    }
    pub(crate) fn excluding_artifacts(mut self, count: usize) -> Self {
        self.model += count;
        self.diagram += count;
        self
    }
    pub fn unsupported_model(&self) -> usize {
        self.model
    }
    pub fn extensions(&self) -> usize {
        self.extensions
    }
    pub fn unsupported_diagram(&self) -> usize {
        self.diagram
    }
    pub fn unevaluated_conditions(&self) -> usize {
        self.opaque
    }
}
