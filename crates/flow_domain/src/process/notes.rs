use super::Process;
use crate::{Documentation, ElementId};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
    vec::Vec,
};

pub(super) type Notes = BTreeMap<ElementId, Vec<Documentation>>;
impl Process {
    pub fn with_documentation(mut self, notes: Notes) -> Self {
        self.notes = Arc::new(notes);
        self
    }
    pub fn documentation(&self, id: &ElementId) -> &[Documentation] {
        self.notes.get(id).map_or(&[], Vec::as_slice)
    }
    pub(super) fn prune_documentation(&mut self) {
        if self.notes.is_empty() {
            return;
        }
        let live: BTreeSet<_> = self
            .id
            .iter()
            .chain(self.nodes.iter().map(|n| n.id()))
            .chain(self.flows.iter().map(|f| f.id()))
            .collect();
        Arc::make_mut(&mut self.notes).retain(|key, _| live.contains(key));
    }
}
