use super::{Arc, ElementId, Process, Vec};
use crate::{Artifact, Category, RootDefinition};

impl Process {
    pub fn root_definitions(&self) -> (&[RootDefinition], &[RootDefinition]) {
        self.roots.split_at(self.preceding_roots)
    }

    pub fn categories(&self) -> impl Iterator<Item = &Category> {
        self.roots.iter().filter_map(RootDefinition::category)
    }

    pub fn store_ids(&self) -> impl Iterator<Item = &ElementId> {
        self.roots.iter().filter_map(RootDefinition::store_id)
    }
    pub fn error_ids(&self) -> impl Iterator<Item = &ElementId> {
        self.roots.iter().filter_map(RootDefinition::error_id)
    }
    pub fn signal_ids(&self) -> impl Iterator<Item = &ElementId> {
        self.roots.iter().filter_map(RootDefinition::signal_id)
    }
    pub fn escalation_ids(&self) -> impl Iterator<Item = &ElementId> {
        self.roots.iter().filter_map(RootDefinition::escalation_id)
    }
    pub fn message_ids(&self) -> impl Iterator<Item = &ElementId> {
        self.roots.iter().filter_map(RootDefinition::message_id)
    }

    pub fn with_roots(
        mut self,
        mut before: Vec<RootDefinition>,
        after: Vec<RootDefinition>,
    ) -> Self {
        self.preceding_roots = before.len();
        before.extend(after);
        let keys = before
            .iter()
            .enumerate()
            .filter_map(|(i, r)| Some((i, r.category()?)))
            .flat_map(|(i, c)| {
                c.values
                    .iter()
                    .enumerate()
                    .map(move |(j, (id, _))| (id.clone(), (i, j)))
            })
            .collect();
        self.category_keys = Arc::new(keys);
        self.roots = Arc::new(before);
        self
    }

    pub fn category_value(&self, key: &ElementId) -> Option<&str> {
        let &(i, j) = self.category_keys.get(key)?;
        self.roots[i].category()?.values[j].1.as_deref()
    }

    pub(super) fn global_calls(&self) -> impl Iterator<Item = (&ElementId, crate::CallKind)> {
        self.roots.iter().filter_map(RootDefinition::global_call)
    }

    pub(super) fn valid_calls(&self) -> bool {
        let processes = self
            .diagrams()
            .filter_map(Self::id)
            .map(|id| (id, crate::CallKind::Process));
        let targets: alloc::collections::BTreeMap<_, _> =
            self.global_calls().chain(processes).collect();
        self.diagrams().all(|page| {
            page.nodes().iter().all(|node| {
                if let crate::NodeKind::CallActivity(kind) = node.kind() {
                    return node.called_element() != page.id()
                        && node.called_element().and_then(|id| targets.get(id)) == Some(&kind)
                        && (kind != crate::CallKind::Process || node.collapsed());
                }
                true
            })
        })
    }

    pub(super) fn valid_event_references(&self) -> bool {
        let errors: alloc::collections::BTreeSet<_> = self.error_ids().collect();
        let signals: alloc::collections::BTreeSet<_> = self.signal_ids().collect();
        let escalations: alloc::collections::BTreeSet<_> = self.escalation_ids().collect();
        let ids: alloc::collections::BTreeSet<_> = self.message_ids().collect();
        self.nodes()
            .iter()
            .filter_map(crate::FlowNode::message_ref)
            .chain(
                self.flows()
                    .iter()
                    .filter_map(crate::SequenceFlow::message_ref),
            )
            .all(|key| ids.contains(key))
            && self
                .nodes()
                .iter()
                .filter_map(crate::FlowNode::escalation_ref)
                .all(|key| escalations.contains(key))
            && self
                .nodes()
                .iter()
                .filter_map(crate::FlowNode::signal_ref)
                .all(|key| signals.contains(key))
            && self
                .nodes()
                .iter()
                .filter_map(crate::FlowNode::error_ref)
                .all(|key| errors.contains(key))
    }

    pub(super) fn valid_groups(&self) -> bool {
        self.artifacts().iter().all(|item| {
            if let Artifact::Group {
                value: Some(key), ..
            } = item
            {
                self.category_keys.contains_key(key)
            } else {
                true
            }
        })
    }
}
