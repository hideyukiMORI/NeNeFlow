use crate::{ElementId, Guide, Process, RevisionId};
use alloc::collections::BTreeMap;
use alloc::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revision {
    pub(crate) maintenance: crate::Maintenance,
    pub(crate) guides: BTreeMap<ElementId, Guide>,
    pub(crate) id: RevisionId,
    pub(crate) reason: String,
    pub(crate) process: Process,
}
impl Revision {
    pub fn maintenance(&self) -> &crate::Maintenance {
        &self.maintenance
    }
    pub fn guides(&self) -> &BTreeMap<ElementId, Guide> {
        &self.guides
    }
    pub fn id(&self) -> RevisionId {
        self.id
    }
    pub fn reason(&self) -> &str {
        &self.reason
    }
    pub fn process(&self) -> &Process {
        &self.process
    }
}
