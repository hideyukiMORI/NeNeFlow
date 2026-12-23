use crate::{DataItem, DataProperty, DataTarget, ElementId, IoParameter};

/// 文書内で型を直接指定する箇所。参照先の指定とは独立。
#[derive(Clone, Copy)]
pub enum ItemSlot<'a> {
    Object(&'a DataItem),
    Reference(&'a DataItem, &'a DataTarget),
    Store(&'a ElementId, Option<&'a str>, Option<&'a ElementId>),
    Input(&'a ElementId, &'a IoParameter),
    Output(&'a ElementId, &'a IoParameter),
    Property(&'a ElementId, &'a DataProperty),
}

impl<'a> ItemSlot<'a> {
    pub fn id(self) -> &'a ElementId {
        match self {
            Self::Object(item) | Self::Reference(item, _) => item.id(),
            Self::Store(id, ..) => id,
            Self::Input(_, p) | Self::Output(_, p) => &p.id,
            Self::Property(_, p) => &p.id,
        }
    }
    pub fn subject(self) -> Option<&'a ElementId> {
        match self {
            Self::Object(item) | Self::Reference(item, _) => item.subject(),
            Self::Store(_, _, id) => id,
            Self::Input(_, p) | Self::Output(_, p) => p.subject.as_ref(),
            Self::Property(_, p) => p.subject.as_ref(),
        }
    }
    pub fn collection(self) -> Option<bool> {
        match self {
            Self::Object(item) => Some(item.is_collection()),
            Self::Input(_, p) | Self::Output(_, p) => Some(p.collection.unwrap_or(false)),
            Self::Property(..) | Self::Store(..) | Self::Reference(..) => None,
        }
    }
}
