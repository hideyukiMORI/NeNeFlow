use flow_domain::Process;

#[derive(Debug, PartialEq, Eq)]
pub struct ParsedPair {
    old: Process,
    new: Process,
}

impl ParsedPair {
    pub(crate) fn from_processes(old: Process, new: Process) -> Self {
        Self {
            old: old.into_review_only(),
            new: new.into_review_only(),
        }
    }

    pub fn old_process(&self) -> &Process {
        &self.old
    }
    pub fn new_process(&self) -> &Process {
        &self.new
    }
}
