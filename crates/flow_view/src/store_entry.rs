use alloc::string::String;
use flow_domain::{ElementId, StoreAttributes};

pub(crate) struct StoreEntry {
    pub(crate) id: ElementId,
    pub(crate) name: Option<String>,
    pub(crate) count: usize,
    pub(crate) attributes: StoreAttributes,
}
