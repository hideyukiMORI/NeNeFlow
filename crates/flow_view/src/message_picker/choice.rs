use alloc::string::String;
use flow_domain::ElementId;

pub(super) enum Choice {
    Create,
    Clear,
    Assign(ElementId, String, usize),
    Remove(ElementId, String),
}
