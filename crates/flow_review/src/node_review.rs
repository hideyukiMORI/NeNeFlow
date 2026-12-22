use crate::LaneAssignment;
use flow_domain::FlowNode;

#[derive(Debug, PartialEq, Eq)]
pub enum NodeReview<'a> {
    OldOnly(&'a FlowNode),
    NewOnly(&'a FlowNode),
    TypeConflict(&'a FlowNode, &'a FlowNode),
    Matched(
        &'a FlowNode,
        &'a FlowNode,
        Option<LaneAssignment<'a>>,
        Option<LaneAssignment<'a>>,
    ),
}
