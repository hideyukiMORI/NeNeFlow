use super::Process;
use crate::{Bounds, FlowNode, NodeKind};
impl Process {
    /// 各内部参加者が固有の平坦なプロセスを参照し、参加者間で通信する図。
    pub fn pool_communication(&self) -> bool {
        let Some(scope) = self.collaboration_scope() else {
            return false;
        };
        if self.id().is_some()
            || self.participant().is_some()
            || self.subplane().is_some()
            || !self.lanes().is_empty()
            || !self.data().is_empty()
            || !self.artifacts().is_empty()
            || !self.data_links().is_empty()
            || !self.io.is_empty()
            || self.pools().count() != scope.processes().len()
            || !self.flows().iter().any(crate::SequenceFlow::is_message)
            || scope.declarations().len() != scope.processes().len()
            || scope.position() > scope.processes().len()
        {
            return false;
        }
        self.communication_members(scope)
    }

    fn communication_members(&self, scope: &crate::CollaborationScope) -> bool {
        let mut owners = alloc::collections::BTreeSet::new();
        for n in self.nodes() {
            let Some(owner) = n.process_scope() else {
                return false;
            };
            if n.bounds().is_none()
                || n.parent().is_some()
                || !scope.processes().contains_key(owner)
                || scope.owner(n.id()) != Some(owner)
            {
                return false;
            }
            if n.internal_pool() {
                if !owners.insert(owner)
                    || self.execution_flag(owner) != crate::ExecutionFlag::NotEnabled
                {
                    return false;
                }
            } else if !n.kind().is_task()
                && !n.kind().is_conditional_gateway()
                && !matches!(
                    n.kind(),
                    NodeKind::Start
                        | NodeKind::End
                        | NodeKind::Parallel
                        | NodeKind::EventBased
                        | NodeKind::TerminateEnd
                        | NodeKind::Intermediate(
                            crate::IntermediateEvent::MessageCatch
                                | crate::IntermediateEvent::TimerCatch
                        )
                )
            {
                return false;
            }
        }
        self.flows().iter().all(|f| {
            let (Some(a), Some(b)) = (scope.owner(f.source()), scope.owner(f.target())) else {
                return false;
            };
            if f.layout().is_none()
                || f.parent().is_some()
                || !owners.contains(a)
                || !owners.contains(b)
            {
                return false;
            }
            if f.is_message() {
                a != b && scope.owner(f.id()) == Some(scope.id())
            } else {
                a == b && scope.owner(f.id()) == Some(a)
            }
        })
    }

    pub fn pools(&self) -> impl Iterator<Item = &FlowNode> {
        self.nodes().iter().filter(|n| n.kind() == NodeKind::Pool)
    }

    pub fn participant(&self) -> Option<&crate::Participant> {
        self.participant.as_deref()
    }
    pub fn with_participant(mut self, value: Option<crate::Participant>) -> Self {
        self.participant = value.map(alloc::sync::Arc::new);
        self
    }
    fn root_ids(&self) -> impl Iterator<Item = &crate::ElementId> {
        self.categories()
            .flat_map(crate::Category::ids)
            .chain(self.global_calls().map(|(id, _)| id))
            .chain(self.message_ids())
            .chain(self.escalation_ids())
            .chain(self.signal_ids())
            .chain(self.error_ids())
            .chain(self.store_ids())
            .chain(self.roots.iter().filter_map(crate::RootDefinition::item_id))
            .chain(self.roots.iter().filter_map(|item| {
                let crate::RootDefinition::Store { attributes, .. } = item else {
                    return None;
                };
                attributes.state.as_ref()?.id.as_ref()
            }))
    }
    /// プロセス内の作図・採番で再利用してはいけない文書側の識別子。
    pub fn document_ids(&self) -> impl Iterator<Item = &crate::ElementId> {
        self.local_ids()
            .chain(self.pages.iter().flat_map(Self::page_ids))
    }
    pub(super) fn local_ids(&self) -> impl Iterator<Item = &crate::ElementId> {
        self.definitions()
            .id()
            .into_iter()
            .chain(
                self.nodes()
                    .iter()
                    .filter_map(|n| n.activity_loop()?.id.as_ref()),
            )
            .chain(self.nodes().iter().filter_map(crate::FlowNode::event_id))
            .chain(
                self.nodes()
                    .iter()
                    .filter_map(|n| n.event_expression()?.id.as_ref()),
            )
            .chain(
                self.flows()
                    .iter()
                    .filter_map(crate::SequenceFlow::condition_id),
            )
            .chain(self.lane_set_id())
            .chain(self.lane_parent().map(|parent| parent.lane.id()))
            .chain(
                self.lane_parent()
                    .and_then(|parent| parent.child_set.as_ref()),
            )
            .chain(self.root_ids())
            .chain(
                self.collaboration_scope()
                    .into_iter()
                    .flat_map(|scope| core::iter::once(scope.id()).chain(scope.processes().keys())),
            )
            .chain(self.artifacts().iter().map(crate::Artifact::id))
            .chain(self.data().iter().flat_map(|item| {
                core::iter::once(item.id()).chain(item.state().and_then(|s| s.id.as_ref()))
            }))
            .chain(self.data_links().iter().map(|link| &link.id))
            .chain(self.properties.values().flatten().flat_map(|item| {
                core::iter::once(&item.id).chain(item.state.as_ref().and_then(|s| s.id.as_ref()))
            }))
            .chain(self.io.values().flat_map(crate::IoSpecification::ids))
            .chain(self.labels().filter_map(|label| label.id.as_ref()))
            .chain(
                self.notes
                    .values()
                    .flatten()
                    .filter_map(|note| note.id.as_ref()),
            )
            .chain(
                self.participant()
                    .into_iter()
                    .flat_map(|p| [&p.id, &p.collaboration]),
            )
            .chain(self.styles().iter().map(crate::LabelStyle::id))
    }
    /// 取り込んだ内部プールの位置を保つ。自動生成のときは余白を再計算する。
    pub fn local_pool(&self) -> Option<Bounds> {
        if let Some(p) = self.participant() {
            return Some(p.bounds.clone());
        }
        self.pools().next()?;
        if self.pools().any(FlowNode::internal_pool) {
            return None;
        }
        let mut left = f64::INFINITY;
        let mut top = f64::INFINITY;
        let mut right = f64::NEG_INFINITY;
        let mut bottom = f64::NEG_INFINITY;
        for b in self
            .nodes()
            .iter()
            .filter(|n| n.kind() != NodeKind::Pool)
            .filter_map(FlowNode::bounds)
            .chain(self.lanes().iter().map(crate::Lane::bounds))
        {
            left = left.min(b.origin().x());
            top = top.min(b.origin().y());
            right = right.max(b.origin().x() + b.width());
            bottom = bottom.max(b.origin().y() + b.height());
        }
        Bounds::new(
            left - 26.,
            top - 28.,
            right - left + 52.,
            bottom - top + 64.,
        )
        .ok()
    }
}
