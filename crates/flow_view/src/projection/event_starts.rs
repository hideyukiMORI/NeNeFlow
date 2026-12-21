use alloc::collections::BTreeMap;
use flow_domain::{ElementId, FlowNode, NodeKind, Process};

pub(crate) struct EventStarts<'a>(BTreeMap<&'a ElementId, Option<&'a FlowNode>>);

impl<'a> EventStarts<'a> {
    pub(crate) fn new(p: &'a Process) -> Self {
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

    pub(crate) fn marker(&self, owner: &FlowNode) -> Option<&'a FlowNode> {
        if !owner.collapsed() || !owner.event_subprocess() {
            return None;
        }
        self.0
            .get(owner.id())
            .copied()
            .flatten()
            .filter(|n| n.kind() != NodeKind::Start)
    }
}

/// 左上の開始記号と下辺の展開記号が重ならない大きさにする。
pub(crate) fn start_diameter(w: f64, h: f64) -> f64 {
    22_f64.min(w * 0.28).min(h * 0.34)
}
