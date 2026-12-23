use super::{Arc, ElementId, Process};
use crate::{DiagramRejection as Reject, RootDefinition as Root};
use alloc::collections::BTreeMap;

impl Process {
    pub fn messages(&self) -> impl Iterator<Item = (&ElementId, Option<&str>)> {
        self.roots.iter().filter_map(|r| {
            if let Root::Message { id, name } = r {
                Some((id, name.as_deref()))
            } else {
                None
            }
        })
    }

    fn message_refs(&self) -> impl Iterator<Item = &ElementId> {
        self.diagrams().flat_map(|p| {
            p.nodes()
                .iter()
                .filter_map(crate::FlowNode::message_ref)
                .chain(
                    p.flows()
                        .iter()
                        .filter_map(crate::SequenceFlow::message_ref),
                )
        })
    }

    pub fn message_usage(&self) -> BTreeMap<&ElementId, usize> {
        let mut counts = BTreeMap::new();
        for id in self.message_refs() {
            *counts.entry(id).or_default() += 1;
        }
        counts
    }

    pub(super) fn valid_messages(&self) -> bool {
        let ids: alloc::collections::BTreeSet<_> = self.message_ids().collect();
        self.message_refs().all(|key| ids.contains(key))
    }

    pub fn created_message(&self, id: ElementId, name: &str) -> Result<Self, Reject> {
        if name.trim().is_empty() {
            return Err(Reject::TaskNameRequired);
        }
        self.check_new_id(&id).map_err(Reject::DuplicateId)?;
        let mut next = self.clone();
        Arc::make_mut(&mut next.roots).push(Root::Message {
            id,
            name: Some(name.into()),
        });
        Ok(next)
    }

    pub fn removed_message(&self, id: &ElementId) -> Result<Self, Reject> {
        if !self.message_ids().any(|key| key == id) || self.message_refs().any(|key| key == id) {
            return Err(Reject::InvalidTarget);
        }
        let (before, after) = self.root_definitions();
        let keep = |items: &[Root]| {
            items
                .iter()
                .filter(|r| r.message_id() != Some(id))
                .cloned()
                .collect()
        };
        Ok(self.clone().with_roots(keep(before), keep(after)))
    }

    pub fn assigned_message(
        &self,
        page: Option<&ElementId>,
        node: &ElementId,
        target: Option<&ElementId>,
    ) -> Result<Self, Reject> {
        if target.is_some_and(|id| !self.message_ids().any(|key| id == key)) {
            return Err(Reject::InvalidTarget);
        }
        let mut next = self.clone();
        let owner = if let Some(key) = page {
            Arc::make_mut(&mut next.pages)
                .iter_mut()
                .find(|p| p.id() == Some(key))
                .ok_or(Reject::InvalidTarget)?
        } else {
            &mut next
        };
        let event = Arc::make_mut(&mut owner.nodes)
            .iter_mut()
            .find(|n| n.id() == node)
            .ok_or(Reject::UnknownNode)?;
        event.set_event_message(target.cloned())?;
        Ok(next)
    }
}
