use flow_domain::{FlowNode, Lane};

#[derive(Debug, PartialEq, Eq)]
pub enum NodeReview<'a> {
    OldOnly(&'a FlowNode),
    NewOnly(&'a FlowNode),
    TypeConflict(&'a FlowNode, &'a FlowNode),
    Matched(
        &'a FlowNode,
        &'a FlowNode,
        Option<&'a Lane>,
        Option<&'a Lane>,
    ),
}
