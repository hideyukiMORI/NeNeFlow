use crate::ChangeKind;
use flow_domain::{ElementId, Participant, Process};

/// プロセス名と明示的な内部参加者の変更。台帳の登録名は含めない。
#[derive(Debug, PartialEq, Eq)]
pub enum NameReview<'a> {
    Process {
        id: &'a ElementId,
        old: Option<&'a str>,
        new: Option<&'a str>,
    },
    Participant {
        old: &'a Participant,
        new: &'a Participant,
    },
    Pending {
        old: Option<&'a Participant>,
        new: Option<&'a Participant>,
    },
}

impl<'a> NameReview<'a> {
    pub(crate) fn process(id: &'a ElementId, old: &'a Process, new: &'a Process) -> Option<Self> {
        let value = |p: &'a Process| match p.collaboration_scope() {
            Some(scope) => scope.processes().get(id).and_then(|name| name.as_deref()),
            None => p.name(),
        };
        let (old, new) = (value(old), value(new));
        (old != new).then_some(Self::Process { id, old, new })
    }

    pub(crate) fn participant(old: &'a Process, new: &'a Process) -> Option<Self> {
        let (old, new) = (old.participant(), new.participant());
        match (old, new) {
            (None, None) => None,
            (Some(a), Some(b)) if a.id == b.id && a.collaboration == b.collaboration => {
                (a.name != b.name).then_some(Self::Participant { old: a, new: b })
            }
            (Some(_), Some(_)) | (Some(_), None) | (None, Some(_)) => {
                Some(Self::Pending { old, new })
            }
        }
    }
    pub(crate) fn kind(&self) -> ChangeKind {
        match self {
            Self::Process { .. } | Self::Participant { .. } => ChangeKind::Name,
            Self::Pending { .. } => ChangeKind::Pending,
        }
    }
}
