use super::{Process, Reject};
use crate::{BranchRole, Condition, ElementId, Expression, FlowSource, NodeKind, SequenceFlow};
use alloc::{collections::BTreeMap, vec::Vec};
use core::num::NonZeroUsize;

mod wait_branches;
use wait_branches::WaitBranches;

fn rank(index: usize) -> Result<NonZeroUsize, Reject> {
    NonZeroUsize::new(index + 1).ok_or(Reject::InvalidOutgoing)
}

fn prior_order(flow: &SequenceFlow) -> usize {
    match flow.origin() {
        FlowSource::Branch {
            outgoing: Some(order),
            ..
        } => order.get(),
        FlowSource::Node(_)
        | FlowSource::ActivityDefault(_)
        | FlowSource::Branch { outgoing: None, .. } => usize::MAX,
    }
}

fn check_condition(source: NodeKind, flow: &SequenceFlow) -> Result<(), Reject> {
    if flow.is_message() || !source.allows_condition() || flow.is_default() {
        return Err(Reject::InvalidCondition);
    }
    Ok(())
}

fn assign_order(flows: &mut [SequenceFlow], indices: &[usize]) -> Result<(), Reject> {
    let mut sorted: Vec<_> = indices.iter().copied().enumerate().collect();
    sorted.sort_by_key(|&(_, index)| prior_order(&flows[index]));
    for (position, (document, index)) in sorted.into_iter().enumerate() {
        let flow = &mut flows[index];
        let role = if flow.is_default() {
            BranchRole::Default
        } else {
            BranchRole::Regular
        };
        flow.set_origin(FlowSource::Branch {
            id: flow.source().clone(),
            role,
            document: rank(document)?,
            outgoing: Some(rank(position)?),
        });
    }
    Ok(())
}

impl Process {
    /// イベント待機の分岐は2本以上。待機先への別の順序フローは禁止。
    pub(super) fn check_waits(
        &self,
        extra: Option<(&ElementId, &ElementId)>,
    ) -> Result<(), Reject> {
        use crate::IntermediateEvent as Event;
        let mut gateways: BTreeMap<_, WaitBranches> = self
            .nodes()
            .iter()
            .filter(|n| n.kind() == NodeKind::EventBased)
            .map(|n| (n.id(), WaitBranches::new()))
            .collect();
        if gateways.is_empty() {
            return Ok(());
        }
        let attached: alloc::collections::BTreeSet<_> = self
            .nodes()
            .iter()
            .filter_map(|n| n.attachment().map(|a| &a.activity))
            .collect();
        let mut targets: BTreeMap<_, (NodeKind, usize, bool)> = self
            .nodes()
            .iter()
            .filter(|n| {
                !attached.contains(n.id())
                    && matches!(
                        n.kind(),
                        NodeKind::ReceiveTask
                            | NodeKind::Intermediate(
                                Event::ConditionalCatch
                                    | Event::SignalCatch
                                    | Event::TimerCatch
                                    | Event::MessageCatch
                            )
                    )
            })
            .map(|n| (n.id(), (n.kind(), 0, false)))
            .collect();
        let existing = self
            .flows()
            .iter()
            .filter(|f| !f.is_message())
            .map(|f| (f.source(), f.target()));
        for (from, to) in existing.chain(extra) {
            if let Some((kind, count, waiting)) = targets.get_mut(to) {
                *count += 1;
                if let Some(branches) = gateways.get_mut(from) {
                    *waiting = true;
                    branches.add(*kind)?;
                }
            } else if gateways.contains_key(from) {
                return Err(Reject::InvalidTarget);
            }
        }
        if targets
            .values()
            .any(|&(_, count, waiting)| waiting && count > 1)
        {
            return Err(Reject::InvalidTarget);
        }
        if gateways.values().any(|branches| branches.count() < 2) {
            return Err(Reject::InvalidOutgoing);
        }
        Ok(())
    }

    // 起点の付替え直後は、加わった線だけがまだ明示順を持たない。
    pub(super) fn refresh_orders(&mut self) -> Result<(), Reject> {
        self.check_event_connections(None)?;
        self.refresh_refs();
        let mut groups: BTreeMap<_, Vec<usize>> = self
            .nodes
            .iter()
            .filter(|node| node.kind().is_conditional_gateway())
            .map(|node| (node.id(), Vec::new()))
            .collect();
        for (index, flow) in self.flows.iter().enumerate() {
            if let Some(indices) = groups.get_mut(flow.source()) {
                indices.push(index);
            }
        }
        let flows = alloc::sync::Arc::make_mut(&mut self.flows);
        for indices in groups.values() {
            assign_order(flows, indices)?;
        }
        Ok(())
    }

    pub fn with_outgoing(&self, gateway: &ElementId, order: &[ElementId]) -> Result<Self, Reject> {
        if !self.node(gateway)?.kind().is_conditional_gateway() {
            return Err(Reject::InvalidOutgoing);
        }
        let mut ranks = BTreeMap::new();
        for (index, id) in order.iter().enumerate() {
            if ranks.insert(id, rank(index)?).is_some() {
                return Err(Reject::InvalidOutgoing);
            }
        }
        let mut next = self.clone();
        for flow in next
            .edit_flows()
            .iter_mut()
            .filter(|flow| flow.source() == gateway)
        {
            let Some(position) = ranks.remove(flow.id()) else {
                return Err(Reject::InvalidOutgoing);
            };
            flow.set_outgoing(position)?;
        }
        if !ranks.is_empty() {
            return Err(Reject::InvalidOutgoing);
        }
        Ok(next)
    }

    pub fn can_set_default(&self, flow: &SequenceFlow) -> bool {
        !flow.is_message()
            && flow.condition() == Condition::Absent
            && self
                .node(flow.source())
                .is_ok_and(|node| node.kind().allows_condition())
    }

    pub fn with_default_flow(
        &self,
        source: &ElementId,
        selected: Option<&ElementId>,
    ) -> Result<Self, Reject> {
        if !self.node(source)?.kind().allows_condition() {
            return Err(Reject::InvalidDefault);
        }
        if let Some(id) = selected {
            let candidate = &self.flows[self.flow_index(id)?];
            if candidate.source() != source || !self.can_set_default(candidate) {
                return Err(Reject::InvalidDefault);
            }
        }
        let mut next = self.clone();
        for flow in next
            .edit_flows()
            .iter_mut()
            .filter(|flow| !flow.is_message() && flow.source() == source)
        {
            let role = if selected == Some(flow.id()) {
                BranchRole::Default
            } else {
                BranchRole::Regular
            };
            flow.set_role(role);
        }
        Ok(next)
    }

    /// 参照の整合性は読取境界で検査する。ここでは編集固有の名称と条件を確認する。
    pub fn check_edit_rules(&self) -> Result<(), Reject> {
        if !self.valid_calls() || !self.valid_messages() {
            return Err(Reject::InvalidTarget);
        }
        self.check_item_types()?;
        self.diagrams().try_for_each(Self::check_page)
    }

    fn check_page(&self) -> Result<(), Reject> {
        self.check_scopes()?;
        self.check_boundaries()?;
        if self
            .lanes()
            .iter()
            .any(|l| l.process_scope().is_some() || l.vertical() || l.review_child())
            || (self.vertical_pool() && !self.lanes().is_empty())
        {
            return Err(Reject::InvalidLane);
        }
        if !self.valid_groups() || !self.valid_event_references() {
            return Err(Reject::InvalidTarget);
        }
        self.check_directions()?;
        self.check_event_connections(None)?;
        let mut kinds = BTreeMap::new();
        for node in self.nodes() {
            node.check_stored_name()?;
            if node.kind().is_conditional_event() && node.event_expression().is_none() {
                return Err(Reject::InvalidTarget);
            }
            if matches!(
                node.kind(),
                NodeKind::Intermediate(crate::IntermediateEvent::Catch)
            ) {
                return Err(Reject::InvalidTarget);
            }
            kinds.insert(node.id(), node.kind());
        }
        for flow in self.flows() {
            if matches!(flow.origin(), FlowSource::ActivityDefault(_))
                && (flow.is_message()
                    || !kinds
                        .get(flow.source())
                        .is_some_and(|kind| kind.is_activity()))
            {
                return Err(Reject::InvalidDefault);
            }
            if flow.condition() != Condition::Absent {
                let source = kinds.get(flow.source()).ok_or(Reject::UnknownNode)?;
                check_condition(*source, flow)?;
            }
        }
        Ok(())
    }

    pub fn check_flow_condition(&self, flow: &SequenceFlow) -> Result<(), Reject> {
        check_condition(self.node(flow.source())?.kind(), flow)
    }

    pub fn with_condition(
        &self,
        id: &ElementId,
        expression: Option<Expression>,
    ) -> Result<Self, Reject> {
        let index = self.flow_index(id)?;
        let flow = &self.flows[index];
        if expression.is_some() {
            self.check_flow_condition(flow)?;
        }
        let mut next = self.clone();
        next.edit_flows()[index].set_expression(expression);
        Ok(next)
    }
}
