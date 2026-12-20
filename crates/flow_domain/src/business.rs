use crate::{BusinessId, Process, RevisionId};
use alloc::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Business {
    revision: RevisionId,
    name: String,
    current: Process,
    draft: Option<Process>,
}

fn name_of(value: &str) -> Option<String> {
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
            revision: RevisionId::first(id),
            name: name_of(name)?,
            current,
            draft: None,
        })
    }
    pub fn id(&self) -> BusinessId {
        self.revision.business()
    }
    pub fn revision(&self) -> RevisionId {
        self.revision
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn current(&self) -> &Process {
        &self.current
    }
    pub fn draft(&self) -> Option<&Process> {
        self.draft.as_ref()
    }
    pub fn working_copy(&self) -> &Process {
        self.draft().unwrap_or(self.current())
    }
    pub fn renamed(&self, name: &str) -> Option<Self> {
        Some(Self {
            name: name_of(name)?,
            ..self.clone()
        })
    }
    pub fn with_draft(&self, process: Process) -> Option<Self> {
        if process.is_review_only() {
            return None;
        }
        Some(Self {
            draft: Some(process),
            ..self.clone()
        })
    }
}
