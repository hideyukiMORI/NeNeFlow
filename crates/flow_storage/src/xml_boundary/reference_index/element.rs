use flow_domain::NodeKind;

#[derive(Clone, Copy)]
pub(super) enum Element {
    Node(NodeKind),
    Flow,
    Other,
}

impl Element {
    pub(super) fn named(local: &str) -> Self {
        match local {
            "startEvent" => Self::Node(NodeKind::Start),
            "endEvent" => Self::Node(NodeKind::End),
            "task" => Self::Node(NodeKind::Task),
            "exclusiveGateway" => Self::Node(NodeKind::Exclusive),
            "sequenceFlow" => Self::Flow,
            _ => Self::Other,
        }
    }
}
