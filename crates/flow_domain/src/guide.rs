use crate::{ElementId, RevisionId, business::short_text};
use alloc::string::String;

pub type GuideKey = (RevisionId, ElementId);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guide {
    owner: String,
    path: String,
}
impl Guide {
    pub fn new(owner: &str, path: &str) -> Option<Self> {
        let owner = if owner.is_empty() {
            String::new()
        } else {
            short_text(owner)?
        };
        if owner.is_empty() && path.is_empty() {
            return None;
        }
        Some(Self {
            owner,
            path: path.into(),
        })
    }
    pub fn owner(&self) -> &str {
        &self.owner
    }
    pub fn path(&self) -> &str {
        &self.path
    }
    pub fn filename(&self) -> &str {
        self.path.rsplit('\\').next().unwrap_or("")
    }
}
