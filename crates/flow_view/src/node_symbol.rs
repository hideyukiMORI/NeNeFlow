use flow_domain::{FlowNode, NodeKind};

#[derive(Clone, Copy)]
pub(crate) struct NodeSymbol {
    pub(crate) kind: NodeKind,
    pub(crate) collapsed: bool,
    pub(crate) marker_visible: bool,
    pub(crate) non_interrupting: bool,
}
impl NodeSymbol {
    pub(crate) fn plain(kind: NodeKind) -> Self {
        Self {
            kind,
            collapsed: false,
            marker_visible: true,
            non_interrupting: false,
        }
    }
}
impl From<&FlowNode> for NodeSymbol {
    fn from(node: &FlowNode) -> Self {
        Self {
            kind: node.kind(),
            collapsed: node.collapsed(),
            marker_visible: node.marker_visible(),
            non_interrupting: node.non_interrupting(),
        }
    }
}
