use super::{Process, Reject};
use crate::{ElementId, IoSetChange as Change, IoSetTarget, IoSpecification};
use alloc::sync::Arc;

impl Process {
    pub fn can_edit_io_sets(&self, task: &ElementId) -> bool {
        self.io_for_edit(task).is_ok()
    }
    fn io_for_edit(&self, task: &ElementId) -> Result<&IoSpecification, Reject> {
        self.check_data_scope()?;
        self.parameter_owner(task)?;
        self.task_io(task).ok_or(Reject::InvalidTarget)
    }

    pub fn changed_io_set(
        &self,
        target: IoSetTarget<'_>,
        change: Change<'_>,
        issued: Option<ElementId>,
    ) -> Result<Self, Reject> {
        let spec = self.io_for_edit(target.task)?;
        if let Some(id) = &issued {
            self.check_new_id(id).map_err(Reject::DuplicateId)?;
        }
        let updated = spec
            .edited_set(target, change, issued)
            .ok_or(Reject::InvalidTarget)?;
        let mut next = self.clone();
        Arc::make_mut(&mut next.io).insert(target.task.clone(), updated);
        Ok(next)
    }
}
