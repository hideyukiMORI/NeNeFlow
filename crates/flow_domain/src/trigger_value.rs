use crate::{ElementId, RootDefinition};

/// 起動・通知に使う共通定義。各図形の参照先の比較とは独立に照合する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerValue<'a> {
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

impl<'a> TriggerValue<'a> {
    pub fn project(item: &'a RootDefinition) -> Option<(&'a ElementId, Self)> {
        use RootDefinition as Root;
        match item {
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
            Root::GlobalTask { .. }
            | Root::GlobalUserTask { .. }
            | Root::Category(_)
            | Root::Store { .. } => None,
        }
    }
}
