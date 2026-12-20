use super::{BTreeMap, BTreeSet, Business, GuideKey};
use crate::{ElementId, Guide, GuideChange, RevisionId};

impl Business {
    pub fn pending(&self) -> &BTreeSet<GuideKey> {
        &self.pending
    }
    pub fn guide(&self, key: &GuideKey) -> Option<&Guide> {
        self.version(key.0)?.guides().get(&key.1)
    }
    pub fn with_pending(mut self, keys: BTreeSet<GuideKey>) -> Option<Self> {
        if !keys.is_subset(&self.pending) {
            return None;
        }
        self.pending = keys;
        Some(self)
    }
    pub fn with_guides(mut self, guides: BTreeMap<ElementId, Guide>) -> Option<Self> {
        if !self.current.guides.is_empty() {
            return None;
        }
        let ids = self
            .current()
            .nodes()
            .iter()
            .map(|n| n.id())
            .collect::<BTreeSet<_>>();
        if guides.keys().any(|id| !ids.contains(id)) {
            return None;
        }
        self.current.guides = guides;
        Some(self)
    }
    pub fn change_guide(mut self, base: RevisionId, change: GuideChange<'_>) -> Option<Self> {
        if self.revision() != base {
            return None;
        }
        match change {
            GuideChange::Owner(id, owner) => {
                let path = self.current.guides.get(id).map_or("", Guide::path);
                self.set_guide(id, owner.trim(), path.into())?;
            }
            GuideChange::Document(id, path) => {
                let owner = self.current.guides.get(id).map_or("", Guide::owner);
                let copied: alloc::string::String = owner.into();
                self.set_guide(id, &copied, path.into())?;
            }
            GuideChange::Transfer(key, id) => {
                if !self.pending.remove(key) || self.current.guides.contains_key(id) {
                    return None;
                }
                let item = self.guide(key)?.clone();
                self.set_guide(id, item.owner(), item.path().into())?;
            }
            GuideChange::Dismiss(key) => {
                if !self.pending.remove(key) {
                    return None;
                }
            }
        }
        Some(self)
    }
    fn set_guide(
        &mut self,
        id: &ElementId,
        owner: &str,
        path: alloc::string::String,
    ) -> Option<()> {
        if !self.current().nodes().iter().any(|n| n.id() == id) {
            return None;
        }
        if owner.is_empty() && path.is_empty() {
            self.current.guides.remove(id);
        } else {
            self.current
                .guides
                .insert(id.clone(), Guide::new(owner, &path)?);
        }
        Some(())
    }
}

#[cfg(test)]
mod tests;
