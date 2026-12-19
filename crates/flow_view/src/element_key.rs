use flow_domain::ElementId;
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum ElementKey<'a> {
    Flow(&'a ElementId),
    Node(&'a ElementId),
}
