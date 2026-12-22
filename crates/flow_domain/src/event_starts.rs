use crate::{ElementId, FlowNode, Process};
use alloc::collections::BTreeMap;

pub struct EventStarts<'a>(BTreeMap<&'a ElementId, Option<&'a FlowNode>>);

impl<'a> EventStarts<'a> {
    pub fn new(p: &'a Process) -> Self {
        let mut entries = BTreeMap::new();
        for node in p.nodes() {
            if node.kind().is_start()
                && let Some(parent) = node.parent()
            {
                entries
                    .entry(parent)
                    .and_modify(|v| *v = None)
                    .or_insert(Some(node));
            }
        }
        Self(entries)
    }

    pub fn unique(&self, owner: &FlowNode) -> Option<&'a FlowNode> {
        if !owner.event_subprocess() {
            return None;
        }
        self.0.get(owner.id()).copied().flatten()
    }
}
