use crate::MatchedFlow;
use flow_domain::SequenceFlow;

/// 片側だけの経路には、再採番された未確定の候補も含まれる。
#[derive(Debug, PartialEq, Eq)]
pub enum FlowReview<'a> {
    OldOnly(&'a SequenceFlow),
    NewOnly(&'a SequenceFlow),
    Node(crate::NodeReview<'a>),
    Names(crate::NameReview<'a>),
    Execution {
        id: &'a flow_domain::ElementId,
        old: flow_domain::ExecutionFlag,
        new: flow_domain::ExecutionFlag,
    },
    Trigger {
        id: &'a flow_domain::ElementId,
        old: Option<flow_domain::TriggerValue<'a>>,
        new: Option<flow_domain::TriggerValue<'a>>,
    },
    Annotation {
        id: &'a flow_domain::ElementId,
        old: Option<crate::AnnotationValue<'a>>,
        new: Option<crate::AnnotationValue<'a>>,
    },
    Documentation {
        owner: crate::DocumentationOwner<'a>,
        old: &'a [flow_domain::Documentation],
        new: &'a [flow_domain::Documentation],
    },
    Matched(MatchedFlow<'a>),
}
