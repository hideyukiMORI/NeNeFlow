use alloc::collections::BTreeMap;
use flow_domain::{ElementId, FlowNode, NodeKind, Process};

pub(crate) struct HeadingLimits<'a>(BTreeMap<&'a ElementId, f64>);

impl<'a> HeadingLimits<'a> {
    pub(crate) fn new(p: &'a Process) -> Self {
        let mut limits = BTreeMap::new();
        for node in p.nodes() {
            if node.kind() == NodeKind::Pool {
                continue;
            }
            let (Some(owner), Some(b)) = (node.parent().or(node.process_scope()), node.bounds())
            else {
                continue;
            };
            let top = b.origin().y();
            let current = limits.entry(owner).or_insert(top);
            *current = current.min(top);
        }
        Self(limits)
    }

    pub(crate) fn height(&self, node: &FlowNode, scale: f64) -> f32 {
        let owner = node.called_element().unwrap_or(node.id());
        if !node.collapsed()
            && node.kind().process_container()
            && let (Some(top), Some(b)) = (self.0.get(owner), node.bounds())
        {
            return ((top - b.origin().y()) * scale).clamp(0., 27.) as f32;
        }
        27.
    }
}
