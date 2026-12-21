use crate::xml_boundary::{END, GATEWAY, PARALLEL, START, TASK};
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
            START => Self::Node(NodeKind::Start),
            END => Self::Node(NodeKind::End),
            TASK => Self::Node(NodeKind::Task),
            GATEWAY => Self::Node(NodeKind::Exclusive),
            PARALLEL => Self::Node(NodeKind::Parallel),
            "sequenceFlow" => Self::Flow,
            _ => Self::Other,
        }
    }
}
