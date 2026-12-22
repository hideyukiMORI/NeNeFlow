use crate::MatchedFlow;
use flow_domain::SequenceFlow;

/// 片側だけの経路には、再採番された未確定の候補も含まれる。
#[derive(Debug, PartialEq, Eq)]
pub enum FlowReview<'a> {
    OldOnly(&'a SequenceFlow),
    NewOnly(&'a SequenceFlow),
    Node(crate::NodeReview<'a>),
    Documentation {
        owner: crate::DocumentationOwner<'a>,
        old: &'a [flow_domain::Documentation],
        new: &'a [flow_domain::Documentation],
    },
    Matched(MatchedFlow<'a>),
}
