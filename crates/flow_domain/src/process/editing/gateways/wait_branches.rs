use super::{NodeKind, Reject};

pub(super) struct WaitBranches {
    count: usize,
    receiver: Option<NodeKind>,
}

impl WaitBranches {
    pub(super) fn new() -> Self {
        Self {
            count: 0,
            receiver: None,
        }
    }
    pub(super) fn count(&self) -> usize {
        self.count
    }
    pub(super) fn add(&mut self, kind: NodeKind) -> Result<(), Reject> {
        if kind.message_direction().is_some() {
            if self.receiver.is_some_and(|prior| prior != kind) {
                return Err(Reject::InvalidTarget);
            }
            self.receiver = Some(kind);
        }
        self.count += 1;
        Ok(())
    }
}
