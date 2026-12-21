use crate::{ElementId, FlowNode, SequenceFlow};

/// 宣言順を保持する対象。プールとメッセージは別の collaboration に属する。
#[derive(Clone, Copy)]
pub enum ModelItem<'a> {
    Data(&'a crate::DataItem),
    Node(&'a FlowNode),
    Flow(&'a SequenceFlow),
}
impl<'a> ModelItem<'a> {
    pub fn id(&self) -> &'a ElementId {
        match self {
            Self::Data(d) => d.id(),
            Self::Node(n) => n.id(),
            Self::Flow(f) => f.id(),
        }
    }
    pub fn parent(&self) -> Option<&'a ElementId> {
        match self {
            Self::Data(_) => None,
            Self::Node(n) => n.parent(),
            Self::Flow(f) => f.parent(),
        }
    }
}
