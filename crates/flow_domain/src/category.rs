use crate::ElementId;
use alloc::{string::String, vec::Vec};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Category {
    pub id: ElementId,
    pub name: Option<String>,
    pub values: Vec<(ElementId, Option<String>)>,
}

impl Category {
    pub fn ids(&self) -> impl Iterator<Item = &ElementId> {
        core::iter::once(&self.id).chain(self.values.iter().map(|(id, _)| id))
    }
}
