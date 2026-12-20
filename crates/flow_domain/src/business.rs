mod guides;
use crate::{BusinessId, GuideKey, Process, Revision, RevisionId};
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::{string::String, vec::Vec};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Business {
    pending: BTreeSet<GuideKey>,
    history: Vec<Revision>,
    name: String,
    current: Revision,
    draft: Option<Process>,
}

pub(crate) fn short_text(value: &str) -> Option<String> {
    let text = value.trim();
    if text.is_empty() || text.chars().count() > 120 || text.chars().any(char::is_control) {
        return None;
    }
    Some(text.into())
}

impl Business {
    pub fn first(id: BusinessId, name: &str, current: Process) -> Option<Self> {
        if current.is_review_only() || current.nodes().is_empty() {
            return None;
        }
        Some(Self {
            pending: BTreeSet::new(),
            history: Vec::new(),
            name: short_text(name)?,
            current: Revision {
                maintenance: crate::Maintenance::empty(),
                guides: BTreeMap::new(),
                id: RevisionId::first(id),
                reason: "初版登録".into(),
                process: current,
            },
            draft: None,
        })
    }
    pub fn id(&self) -> BusinessId {
        self.current.id.business()
    }
    pub fn revision(&self) -> RevisionId {
        self.current.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn current(&self) -> &Process {
        self.current.process()
    }
    pub fn version(&self, id: RevisionId) -> Option<&Revision> {
        if id == self.current.id {
            return Some(&self.current);
        }
        self.history
            .get(id.number() as usize - 1)
            .filter(|v| v.id == id)
    }
    pub fn revisions(&self) -> impl DoubleEndedIterator<Item = &Revision> {
        self.history.iter().chain(core::iter::once(&self.current))
    }
    pub fn published(mut self, reason: &str) -> Option<Self> {
        let process = self.draft.take()?;
        if process.nodes().is_empty() {
            return None;
        }
        self.pending.extend(
            self.current
                .guides
                .keys()
                .map(|key| (self.current.id, key.clone())),
        );
        let next = Revision {
            maintenance: self.maintenance().inherited(),
            guides: BTreeMap::new(),
            id: self.current.id.next()?,
            reason: short_text(reason)?,
            process,
        };
        self.history
            .push(core::mem::replace(&mut self.current, next));
        Some(self)
    }
    pub fn restored(&self, id: RevisionId) -> Option<Self> {
        if id == self.current.id || self.draft.is_some() {
            return None;
        }
        self.clone().with_draft(self.version(id)?.process.clone())
    }
    pub fn maintenance(&self) -> &crate::Maintenance {
        self.current.maintenance()
    }
    pub fn with_maintenance(mut self, plan: crate::Maintenance) -> Self {
        self.current.maintenance = plan;
        self
    }
    pub fn maintain(
        mut self,
        id: RevisionId,
        today: crate::Day,
        change: crate::MaintenanceChange<'_>,
    ) -> Option<Self> {
        if id != self.revision() {
            return None;
        }
        self.current.maintenance.change(today, change)?;
        Some(self)
    }
    pub fn draft(&self) -> Option<&Process> {
        self.draft.as_ref()
    }
    pub fn working_copy(&self) -> &Process {
        self.draft().unwrap_or(self.current())
    }
    pub fn renamed(&self, name: &str) -> Option<Self> {
        Some(Self {
            name: short_text(name)?,
            ..self.clone()
        })
    }
    pub fn with_draft(mut self, process: Process) -> Option<Self> {
        if process.is_review_only() {
            return None;
        }
        self.draft = Some(process);
        Some(self)
    }
}
