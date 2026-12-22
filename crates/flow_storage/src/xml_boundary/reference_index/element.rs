use crate::xml_boundary::{
    END, GATEWAY, MANUAL_TASK, PARALLEL, RECEIVE_TASK, SEND_TASK, SERVICE_TASK, START, TASK,
    USER_TASK,
};
use flow_domain::NodeKind;

#[derive(Clone, Copy)]
pub(super) enum Element {
    Node(NodeKind),
    Flow,
    Association,
    Other,
}

impl Element {
    pub(super) fn is_flow_element(self) -> bool {
        match self {
            Self::Node(_) | Self::Flow => true,
            Self::Association | Self::Other => false,
        }
    }
    pub(super) fn named(local: &str) -> Self {
        match local {
            crate::xml_boundary::BOUNDARY => {
                Self::Node(NodeKind::Boundary(flow_domain::BoundaryEvent::Unknown))
            }
            crate::xml_boundary::CATCH => Self::Node(NodeKind::Intermediate(
                flow_domain::IntermediateEvent::Catch,
            )),
            crate::xml_boundary::THROW => Self::Node(NodeKind::Intermediate(
                flow_domain::IntermediateEvent::Throw,
            )),
            START => Self::Node(NodeKind::Start),
            END => Self::Node(NodeKind::End),
            "callActivity" => {
                Self::Node(NodeKind::CallActivity(flow_domain::CallKind::Unspecified))
            }
            crate::xml_boundary::SUB_PROCESS => Self::Node(NodeKind::SubProcess),
            TASK => Self::Node(NodeKind::Task),
            USER_TASK => Self::Node(NodeKind::UserTask),
            SERVICE_TASK => Self::Node(NodeKind::ServiceTask),
            SEND_TASK => Self::Node(NodeKind::SendTask),
            RECEIVE_TASK => Self::Node(NodeKind::ReceiveTask),
            MANUAL_TASK => Self::Node(NodeKind::ManualTask),
            crate::xml_boundary::BUSINESS_RULE_TASK => Self::Node(NodeKind::BusinessRuleTask),
            crate::xml_boundary::SCRIPT_TASK => Self::Node(NodeKind::ScriptTask),
            crate::xml_boundary::INCLUSIVE => Self::Node(NodeKind::Inclusive),
            GATEWAY => Self::Node(NodeKind::Exclusive),
            crate::xml_boundary::EVENT_GATEWAY => Self::Node(NodeKind::EventBased),
            PARALLEL => Self::Node(NodeKind::Parallel),
            "sequenceFlow" => Self::Flow,
            "association" | "dataInputAssociation" | "dataOutputAssociation" => Self::Association,
            _ => Self::Other,
        }
    }
}
