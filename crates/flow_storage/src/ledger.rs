use crate::{
    LedgerFailure as Failure,
    document_file::{snapshot, store},
};
use alloc::{sync::Arc, vec::Vec};
use flow_domain::{Business, BusinessId, Process, RevisionId};
use std::path::Path;

mod backup;
pub(crate) use backup::MAX_BACKUP;
mod codec;

pub struct Ledger {
    path: alloc::boxed::Box<Path>,
    bytes: Vec<u8>,
    entries: Arc<Vec<Business>>,
}

impl Ledger {
    pub fn open(path: &Path) -> Result<Self, Failure> {
        check_path(path)?;
        let (_, bytes) = snapshot(path)?;
        Self::from_bytes(path, bytes)
    }
    fn from_bytes(path: &Path, bytes: Vec<u8>) -> Result<Self, Failure> {
        let entries = Arc::new(codec::decode(&bytes)?);
        Ok(Self {
            path: path.into(),
            bytes,
            entries,
        })
    }
    pub fn create(path: &Path) -> Result<Self, Failure> {
        check_path(path)?;
        let bytes = codec::encode(&[])?;
        store(path, &bytes, None, None)?;
        Ok(Self {
            path: path.into(),
            bytes,
            entries: Arc::new(Vec::new()),
        })
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn entries(&self) -> Arc<Vec<Business>> {
        self.entries.clone()
    }
    pub fn get(&self, id: BusinessId) -> Option<&Business> {
        self.entries
            .get(id.number() as usize - 1)
            .filter(|b| b.id() == id)
    }

    pub fn register(&mut self, name: &str, process: Process) -> Result<BusinessId, Failure> {
        let id = codec::next_id(self.entries.len())?;
        if process.is_review_only() || process.nodes().is_empty() {
            return Err(Failure::Unavailable);
        }
        let item = Business::first(id, name, process).ok_or(Failure::Name)?;
        let mut entries = self.entries.as_ref().clone();
        entries.push(item);
        self.commit(entries)?;
        Ok(id)
    }
    pub fn rename(&mut self, id: BusinessId, name: &str) -> Result<(), Failure> {
        let entry = self.get(id).ok_or(Failure::Unavailable)?;
        let item = entry.renamed(name).ok_or(Failure::Name)?;
        self.replace(item)
    }
    pub fn save_draft(&mut self, id: BusinessId, process: Process) -> Result<(), Failure> {
        let entry = self.get(id).ok_or(Failure::Unavailable)?;
        let item = entry
            .clone()
            .with_draft(process)
            .ok_or(Failure::Unavailable)?;
        self.replace(item)
    }
    pub fn publish(&mut self, base: RevisionId, reason: &str) -> Result<RevisionId, Failure> {
        let entry = self.get(base.business()).ok_or(Failure::Unavailable)?;
        if entry.revision() != base {
            return Err(Failure::Revision);
        }
        if entry.draft().is_none_or(|p| p.nodes().is_empty()) {
            return Err(Failure::MissingDraft);
        }
        let next = entry.clone().published(reason).ok_or(Failure::Reason)?;
        let revision = next.revision();
        self.replace(next)?;
        Ok(revision)
    }
    pub fn restore(&mut self, id: RevisionId) -> Result<(), Failure> {
        let entry = self.get(id.business()).ok_or(Failure::Unavailable)?;
        if entry.draft().is_some() {
            return Err(Failure::DraftExists);
        }
        let next = entry.restored(id).ok_or(Failure::Revision)?;
        self.replace(next)
    }
    pub fn change_guide(
        &mut self,
        id: RevisionId,
        change: flow_domain::GuideChange<'_>,
    ) -> Result<(), Failure> {
        let entry = self.get(id.business()).ok_or(Failure::Revision)?;
        if let flow_domain::GuideChange::Document(_, path) = &change
            && !path.is_empty()
            && !crate::manual_available(path)
        {
            return Err(Failure::Document);
        }
        let updated = entry
            .clone()
            .change_guide(id, change)
            .ok_or(Failure::Guide)?;
        self.replace(updated)
    }
    pub fn maintain(
        &mut self,
        id: RevisionId,
        today: flow_domain::Day,
        change: flow_domain::MaintenanceChange<'_>,
    ) -> Result<(), Failure> {
        let item = self
            .get(id.business())
            .filter(|b| b.revision() == id)
            .ok_or(Failure::Revision)?;
        let invalid = if matches!(change, flow_domain::MaintenanceChange::Owner(_)) {
            Failure::ReviewOwner
        } else {
            Failure::Maintenance
        };
        let updated = item.clone().maintain(id, today, change).ok_or(invalid)?;
        self.replace(updated)
    }
    fn replace(&mut self, item: Business) -> Result<(), Failure> {
        let mut entries = self.entries.as_ref().clone();
        let index = item.id().number() as usize - 1;
        entries[index] = item;
        self.commit(entries)
    }
    fn commit(&mut self, entries: Vec<Business>) -> Result<(), Failure> {
        let bytes = codec::encode(&entries)?;
        if codec::decode(&bytes)? != entries {
            return Err(Failure::Format);
        }
        store(&self.path, &bytes, Some(&self.bytes), None)?;
        self.bytes = bytes;
        self.entries = Arc::new(entries);
        Ok(())
    }
}
fn check_path(path: &Path) -> Result<(), Failure> {
    check_extension(path, "flowbook")
        .then_some(())
        .ok_or(Failure::Format)
}
fn check_extension(path: &Path, extension: &str) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case(extension))
        && path
            .file_name()
            .and_then(|s| s.to_str())
            .is_some_and(|s| !s.contains(':'))
}
