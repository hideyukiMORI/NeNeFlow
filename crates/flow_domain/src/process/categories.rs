use super::{Arc, ElementId, Process, Vec};
use crate::{Artifact, Category};

impl Process {
    pub fn categories(&self) -> &[Category] {
        &self.categories
    }

    pub fn with_categories(mut self, categories: Vec<Category>) -> Self {
        let keys = categories
            .iter()
            .enumerate()
            .flat_map(|(i, c)| {
                c.values
                    .iter()
                    .enumerate()
                    .map(move |(j, (id, _))| (id.clone(), (i, j)))
            })
            .collect();
        self.category_keys = Arc::new(keys);
        self.categories = Arc::new(categories);
        self
    }

    pub fn category_value(&self, key: &ElementId) -> Option<&str> {
        let &(i, j) = self.category_keys.get(key)?;
        self.categories[i].values[j].1.as_deref()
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
