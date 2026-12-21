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
    ordered(grouped, old)
}

fn ordered(mut grouped: Order, old: &Order) -> Order {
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
    pub fn lane_refs(&self, lane: &ElementId) -> &[ElementId] {
        self.members.get(lane).map_or(&[], Vec::as_slice)
    }

    pub fn with_lane_refs(mut self, refs: Order) -> Result<Self, crate::DiagramRejection> {
        let mut current = Arc::unwrap_or_clone(self.members);
        if self
            .lanes
            .first()
            .is_some_and(|l| l.process_scope().is_some())
        {
            let declared: BTreeSet<_> = refs.values().flatten().collect();
            let omitted: BTreeSet<_> = self
                .nodes
                .iter()
                .filter(|n| n.attachment().is_some() && !declared.contains(n.id()))
                .map(crate::FlowNode::id)
                .collect();
            for members in current.values_mut() {
                members.retain(|id| !omitted.contains(id));
            }
            current.retain(|_, members| !members.is_empty());
        }
        if let Some(parent) = self.lane_parent.as_ref().filter(|p| p.lane.vertical())
            && refs.contains_key(parent.lane.id())
        {
            let expected = self
                .lanes
                .iter()
                .filter(|l| l.child_column())
                .filter_map(|l| current.get(l.id()))
                .flatten()
                .cloned()
                .collect();
            current.insert(parent.lane.id().clone(), expected);
        }
        if ordered(current, &refs) != refs {
            return Err(crate::DiagramRejection::InvalidLane);
        }
        self.members = Arc::new(refs);
        Ok(self)
    }

    pub(super) fn refresh_members(&mut self) {
        if self.lanes.is_empty() && self.members.is_empty() {
            return;
        }
        let mut grouped = Order::new();
        for node in self.nodes() {
            if let Some(lane) = self.lane_of(node) {
                grouped
                    .entry(lane.id().clone())
                    .or_default()
                    .push(node.id().clone());
            }
        }
        self.members = Arc::new(ordered(grouped, &self.members));
    }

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
                .any(|n| n.kind().is_conditional_gateway() && outgoing.contains_key(n.id()))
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
