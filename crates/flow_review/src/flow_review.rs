use crate::MatchedFlow;
use flow_domain::SequenceFlow;

/// 片側だけの経路には、再採番された未確定の候補も含まれる。
#[derive(Debug, PartialEq, Eq)]
pub enum FlowReview<'a> {
    OldOnly(&'a SequenceFlow),
    NewOnly(&'a SequenceFlow),
    Node(crate::NodeReview<'a>),
    Names(crate::NameReview<'a>),
    Property {
        task: &'a flow_domain::ElementId,
        old: Option<&'a flow_domain::DataProperty>,
        new: Option<&'a flow_domain::DataProperty>,
    },
    Execution {
        id: &'a flow_domain::ElementId,
        old: flow_domain::ExecutionFlag,
        new: flow_domain::ExecutionFlag,
    },
    TaskIo {
        id: &'a flow_domain::ElementId,
        old: Option<&'a flow_domain::IoSpecification>,
        new: Option<&'a flow_domain::IoSpecification>,
    },
    DataLink {
        id: &'a flow_domain::ElementId,
        old: Option<&'a flow_domain::DataLink>,
        new: Option<&'a flow_domain::DataLink>,
    },
    Data {
        id: &'a flow_domain::ElementId,
        old: Option<crate::DataValue<'a>>,
        new: Option<crate::DataValue<'a>>,
    },
    Definition {
        id: &'a flow_domain::ElementId,
        old: Option<flow_domain::DefinitionValue<'a>>,
        new: Option<flow_domain::DefinitionValue<'a>>,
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
