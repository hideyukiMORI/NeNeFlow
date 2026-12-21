use crate::{ElementId, FlowNode, Lane, SequenceFlow};

pub enum PlaneItem<'a> {
    Data(&'a crate::DataItem),
    Artifact(&'a crate::Artifact),
    Lane(&'a Lane),
    Node(&'a FlowNode),
    Edge(&'a SequenceFlow),
}

impl<'a> PlaneItem<'a> {
    pub fn id(&self) -> &'a ElementId {
        match self {
            Self::Data(d) => d.id(),
            Self::Artifact(a) => a.id(),
            Self::Lane(l) => l.id(),
            Self::Node(n) => n.id(),
            Self::Edge(e) => e.id(),
        }
    }
}
