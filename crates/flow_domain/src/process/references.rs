use super::Process;
use crate::{ElementId, SequenceFlow};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
    vec::Vec,
};

pub(super) type Order = BTreeMap<ElementId, Vec<ElementId>>;

// 指定済みの方向だけを接続から再構成する。既存の並びを保ち、新しい線は文書順で末尾へ。
fn updated(
    old: &Order,
    flows: &[SequenceFlow],
    endpoint: fn(&SequenceFlow) -> &ElementId,
) -> Order {
    let mut grouped = Order::new();
    if old.is_empty() {
        return grouped;
    }
    for flow in flows.iter().filter(|f| !f.is_message()) {
        let key = endpoint(flow);
        if old.contains_key(key) {
            grouped
                .entry(key.clone())
                .or_default()
                .push(flow.id().clone());
        }
    }
    for (key, routes) in &mut grouped {
        if let Some(prior) = old.get(key) {
            let mut remaining: BTreeSet<_> = routes.iter().collect();
            let mut ordered: Vec<_> = prior
                .iter()
                .filter(|r| remaining.remove(*r))
                .cloned()
                .collect();
            ordered.extend(routes.iter().filter(|r| remaining.contains(*r)).cloned());
            *routes = ordered;
        }
    }
    grouped
}

impl Process {
    pub fn incoming_refs(&self, node: &ElementId) -> &[ElementId] {
        self.incoming.get(node).map_or(&[], Vec::as_slice)
    }
    pub fn outgoing_refs(&self, node: &ElementId) -> &[ElementId] {
        self.outgoing.get(node).map_or(&[], Vec::as_slice)
    }

    pub fn with_flow_refs(
        mut self,
        incoming: Order,
        outgoing: Order,
    ) -> Result<Self, crate::DiagramRejection> {
        if updated(&incoming, self.flows(), SequenceFlow::target) != incoming {
            return Err(crate::DiagramRejection::InvalidTarget);
        }
        if updated(&outgoing, self.flows(), SequenceFlow::source) != outgoing
            || self
                .nodes()
                .iter()
                .any(|n| n.kind() == crate::NodeKind::Exclusive && outgoing.contains_key(n.id()))
        {
            return Err(crate::DiagramRejection::InvalidSource);
        }
        self.incoming = Arc::new(incoming);
        self.outgoing = Arc::new(outgoing);
        Ok(self)
    }

    pub(super) fn refresh_refs(&mut self) {
        self.refresh_directions();
        if !self.incoming.is_empty() {
            self.incoming = Arc::new(updated(&self.incoming, self.flows(), SequenceFlow::target));
        }
        if !self.outgoing.is_empty() {
            self.outgoing = Arc::new(updated(&self.outgoing, self.flows(), SequenceFlow::source));
        }
    }
}
