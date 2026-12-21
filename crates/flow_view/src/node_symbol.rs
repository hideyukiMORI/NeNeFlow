use flow_domain::{FlowNode, NodeKind};

#[derive(Clone, Copy)]
pub(crate) struct NodeSymbol {
    pub(crate) kind: NodeKind,
    pub(crate) repeat: Option<flow_domain::LoopMarker>,
    pub(crate) insets: [f64; 4],
    pub(crate) heading_height: f32,
    pub(crate) internal_pool: bool,
    pub(crate) collapsed: bool,
    pub(crate) marker_visible: bool,
    pub(crate) non_interrupting: bool,
}
impl NodeSymbol {
    pub(crate) fn plain(kind: NodeKind) -> Self {
        Self {
            kind,
            repeat: None,
            insets: [0.; 4],
            heading_height: 27.,
            internal_pool: false,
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
            repeat: node.activity_loop().map(|v| v.kind.marker()),
            insets: [0.; 4],
            heading_height: 27.,
            internal_pool: node.internal_pool(),
            collapsed: node.collapsed(),
            marker_visible: node.marker_visible(),
            non_interrupting: node.non_interrupting(),
        }
    }
}
