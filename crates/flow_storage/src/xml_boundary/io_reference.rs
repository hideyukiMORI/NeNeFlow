use alloc::vec::Vec;
use flow_domain::{ElementId, IoSet};

/// tInputSet と tOutputSet の子を XSD の宣言順に並べる。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum IoReference {
    Member,
    Optional,
    WhileExecuting,
    Counterpart,
}

impl IoReference {
    pub(crate) fn elements(input: bool) -> [(&'static str, Self); 4] {
        if input {
            [
                ("dataInputRefs", Self::Member),
                ("optionalInputRefs", Self::Optional),
                ("whileExecutingInputRefs", Self::WhileExecuting),
                ("outputSetRefs", Self::Counterpart),
            ]
        } else {
            [
                ("dataOutputRefs", Self::Member),
                ("optionalOutputRefs", Self::Optional),
                ("whileExecutingOutputRefs", Self::WhileExecuting),
                ("inputSetRefs", Self::Counterpart),
            ]
        }
    }
    pub(crate) fn named(input: bool, name: &str) -> Option<Self> {
        Self::elements(input)
            .into_iter()
            .find_map(|(tag, kind)| (name == tag).then_some(kind))
    }
    pub(crate) fn keys(self, set: &IoSet) -> &[ElementId] {
        match self {
            Self::Member => &set.members,
            Self::Optional => &set.optional,
            Self::WhileExecuting => &set.while_executing,
            Self::Counterpart => &set.counterparts,
        }
    }
    pub(crate) fn append(self, set: &mut IoSet, id: ElementId) {
        let values: &mut Vec<_> = match self {
            Self::Member => &mut set.members,
            Self::Optional => &mut set.optional,
            Self::WhileExecuting => &mut set.while_executing,
            Self::Counterpart => &mut set.counterparts,
        };
        values.push(id);
    }
}
