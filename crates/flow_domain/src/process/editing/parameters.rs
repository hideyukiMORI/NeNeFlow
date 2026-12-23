use super::{Process, Reject};
use crate::{ElementId, IoParameter, IoSpecification};
use alloc::sync::Arc;

impl Process {
    pub fn added_parameter(
        &self,
        task: &ElementId,
        id: ElementId,
        (input, name): (bool, Option<&str>),
    ) -> Result<Self, Reject> {
        self.check_data_edit()?;
        let node = self.node(task)?;
        if node.parent().is_some() || node.bounds().is_none() || !node.kind().supports_task_io() {
            return Err(Reject::InvalidTarget);
        }
        self.check_new_id(&id).map_err(Reject::DuplicateId)?;
        let parameter = IoParameter {
            id,
            name: name.map(Into::into),
            collection: None,
            state: None,
        };
        let spec = IoSpecification::with_parameter(self.task_io(task), input, parameter)
            .ok_or(Reject::InvalidTarget)?;
        let mut next = self.clone();
        Arc::make_mut(&mut next.io).insert(task.clone(), spec);
        Ok(next)
    }
}
