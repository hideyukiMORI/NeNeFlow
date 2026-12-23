use crate::{ElementId, RootDefinition};

/// 文書内で共有する定義。各図形の参照先の比較とは独立に照合する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefinitionValue<'a> {
    Item(crate::ItemKind, bool),
    GlobalTask(Option<&'a str>),
    GlobalUserTask(Option<&'a str>),
    Store(Option<&'a str>, &'a crate::StoreAttributes),
    Message(Option<&'a str>),
    Signal(Option<&'a str>),
    Error {
        name: Option<&'a str>,
        code: Option<&'a str>,
    },
    Escalation {
        name: Option<&'a str>,
        code: Option<&'a str>,
    },
}

impl<'a> DefinitionValue<'a> {
    pub fn project(item: &'a RootDefinition) -> Option<(&'a ElementId, Self)> {
        use RootDefinition as Root;
        match item {
            Root::Item {
                id,
                kind,
                collection,
            } => Some((
                id,
                Self::Item(
                    kind.unwrap_or(crate::ItemKind::Information),
                    collection.unwrap_or(false),
                ),
            )),
            Root::Message { id, name } => Some((id, Self::Message(name.as_deref()))),
            Root::Signal { id, name } => Some((id, Self::Signal(name.as_deref()))),
            Root::Error { id, name, code } => Some((
                id,
                Self::Error {
                    name: name.as_deref(),
                    code: code.as_deref(),
                },
            )),
            Root::Escalation { id, name, code } => Some((
                id,
                Self::Escalation {
                    name: name.as_deref(),
                    code: code.as_deref(),
                },
            )),
            Root::GlobalTask { id, name } => Some((id, Self::GlobalTask(name.as_deref()))),
            Root::GlobalUserTask { id, name } => Some((id, Self::GlobalUserTask(name.as_deref()))),
            Root::Store {
                id,
                name,
                attributes,
            } => Some((id, Self::Store(name.as_deref(), attributes))),
            Root::Category(_) => None,
        }
    }
}
