use crate::xml_boundary::{END, GATEWAY, PARALLEL, SERVICE_TASK, START, TASK, USER_TASK};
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
            crate::xml_boundary::SUB_PROCESS => Self::Node(NodeKind::SubProcess),
            TASK => Self::Node(NodeKind::Task),
            USER_TASK => Self::Node(NodeKind::UserTask),
            SERVICE_TASK => Self::Node(NodeKind::ServiceTask),
            GATEWAY => Self::Node(NodeKind::Exclusive),
            PARALLEL => Self::Node(NodeKind::Parallel),
            "sequenceFlow" => Self::Flow,
            _ => Self::Other,
        }
    }
}
