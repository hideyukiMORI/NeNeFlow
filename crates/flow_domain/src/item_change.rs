use crate::{ElementId, ItemKind};

#[derive(Debug, Clone, Copy)]
pub enum ItemChange<'a> {
    Create {
        target: Option<&'a ElementId>,
        kind: ItemKind,
        collection: bool,
    },
    Assign {
        target: &'a ElementId,
        subject: Option<&'a ElementId>,
    },
    Remove(&'a ElementId),
}
