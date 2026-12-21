use crate::includes_condition_change;
use flow_domain::{ChangeSet, Condition, SequenceFlow};

#[derive(Debug, PartialEq, Eq)]
pub struct MatchedFlow<'a> {
    changes: ChangeSet,
    old: &'a SequenceFlow,
    new: &'a SequenceFlow,
    old_default: Option<&'a str>,
    new_default: Option<&'a str>,
}

impl<'a> MatchedFlow<'a> {
    pub(crate) fn pair(
        old: &'a SequenceFlow,
        new: &'a SequenceFlow,
        old_default: Option<&'a str>,
        new_default: Option<&'a str>,
    ) -> Self {
        Self {
            changes: ChangeSet::compare(
                old.condition(),
                new.condition(),
                &(old.layout(), old.label_bounds()),
                &(new.layout(), new.label_bounds()),
            ),
            old,
            new,
            old_default,
            new_default,
        }
    }

    pub fn old_flow(&self) -> &'a SequenceFlow {
        self.old
    }
    pub fn new_flow(&self) -> &'a SequenceFlow {
        self.new
    }

    pub fn condition_changed(&self) -> bool {
        includes_condition_change(&self.changes())
    }

    pub fn changes(&self) -> ChangeSet {
        self.changes
    }

    pub fn branch_change(&self) -> Option<crate::BranchChange> {
        crate::BranchChange::compare(self.old.origin(), self.new.origin())
    }
    pub fn source_changed(&self) -> bool {
        self.old.source() != self.new.source()
    }
    pub fn target_changed(&self) -> bool {
        self.old.target() != self.new.target()
    }

    pub fn explicit_language_changed(&self) -> bool {
        self.old.language() != self.new.language()
    }

    pub fn old_language(&self) -> Option<&'a str> {
        language(self.old, self.old_default)
    }
    pub fn new_language(&self) -> Option<&'a str> {
        language(self.new, self.new_default)
    }
    pub fn effective_language_changed(&self) -> bool {
        self.old_language() != self.new_language()
    }
}

fn language<'a>(flow: &'a SequenceFlow, default: Option<&'a str>) -> Option<&'a str> {
    match flow.condition() {
        Condition::Absent => None,
        Condition::Expression(_) => flow.language().or(default),
    }
}
