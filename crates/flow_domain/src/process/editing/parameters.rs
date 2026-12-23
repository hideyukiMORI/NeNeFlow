use super::{Process, Reject};
use crate::{ElementId, IoParameter, IoSpecification};
use alloc::sync::Arc;

impl Process {
    pub fn can_add_parameter(&self, task: &ElementId, input: bool) -> bool {
        self.check_data_scope().is_ok()
            && self.parameter_owner(task).is_ok()
            && self
                .task_io(task)
                .is_none_or(|spec| spec.sets(input).len() == 1)
    }

    pub(super) fn parameter_owner(&self, task: &ElementId) -> Result<&crate::Bounds, Reject> {
        let node = self.node(task)?;
        if node.parent().is_some() || !node.kind().supports_task_io() {
            return Err(Reject::InvalidTarget);
        }
        node.bounds().ok_or(Reject::MissingBounds)
    }

    pub fn added_parameter(
        &self,
        task: &ElementId,
        id: ElementId,
        (input, name): (bool, Option<&str>),
    ) -> Result<Self, Reject> {
        self.check_data_scope()?;
        self.parameter_owner(task)?;
        self.check_new_id(&id).map_err(Reject::DuplicateId)?;
        let parameter = IoParameter::new(id, name);
        let spec = IoSpecification::with_parameter(self.task_io(task), input, None, parameter)
            .ok_or(Reject::InvalidTarget)?;
        let mut next = self.clone();
        Arc::make_mut(&mut next.io).insert(task.clone(), spec);
        Ok(next)
    }

    pub fn can_add_property(&self, task: &ElementId) -> bool {
        self.check_data_scope().is_ok() && self.parameter_owner(task).is_ok()
    }

    pub fn added_property(
        &self,
        task: &ElementId,
        id: ElementId,
        name: Option<&str>,
    ) -> Result<Self, Reject> {
        self.check_data_scope()?;
        self.parameter_owner(task)?;
        self.check_new_id(&id).map_err(Reject::DuplicateId)?;
        let mut next = self.clone();
        Arc::make_mut(&mut next.properties)
            .entry(task.clone())
            .or_default()
            .push(crate::DataProperty {
                subject: None,
                id,
                name: name.map(Into::into),
                state: None,
            });
        Ok(next)
    }

    pub(super) fn property_index(&self, task: &ElementId, id: &ElementId) -> Option<usize> {
        self.task_properties(task).iter().position(|p| &p.id == id)
    }

    fn change_property(
        &self,
        task: &ElementId,
        index: usize,
        change: crate::ParameterChange<'_>,
    ) -> Result<Self, Reject> {
        use crate::ParameterChange;
        self.check_data_scope()?;
        self.parameter_owner(task)?;
        let mut next = self.clone();
        let map = Arc::make_mut(&mut next.properties);
        let list = map.get_mut(task).ok_or(Reject::InvalidTarget)?;
        let item = &mut list[index];
        match change {
            ParameterChange::Name(name) => item.name = name.map(Into::into),
            ParameterChange::StateName(name) => crate::DataState::rename(&mut item.state, name),
            ParameterChange::Collection(_) => return Err(Reject::InvalidTarget),
            ParameterChange::Remove => {
                if self.parameter_linked(&item.id) {
                    return Err(Reject::InvalidTarget);
                }
                list.remove(index);
                if list.is_empty() {
                    map.remove(task);
                }
            }
        }
        Ok(next)
    }

    fn parameter_linked(&self, id: &ElementId) -> bool {
        self.data_links()
            .iter()
            .any(|l| l.slot.as_ref() == Some(id))
    }

    fn parameter_spec(&self, task: &ElementId, id: &ElementId) -> Result<&IoSpecification, Reject> {
        self.check_data_scope()?;
        self.parameter_owner(task)?;
        self.task_io(task)
            .filter(|spec| {
                spec.inputs()
                    .iter()
                    .chain(spec.outputs())
                    .any(|item| &item.id == id)
            })
            .ok_or(Reject::InvalidTarget)
    }

    pub fn can_change_parameter(&self, task: &ElementId, id: &ElementId) -> bool {
        if self.property_index(task, id).is_some() {
            return self.can_add_property(task);
        }
        self.parameter_spec(task, id).is_ok()
    }

    fn removable_parameter(
        &self,
        task: &ElementId,
        id: &ElementId,
    ) -> Result<&IoSpecification, Reject> {
        let spec = self.parameter_spec(task, id)?;
        if self.parameter_linked(id) || !spec.permits_removal() {
            return Err(Reject::InvalidTarget);
        }
        Ok(spec)
    }

    pub fn can_remove_parameter(&self, task: &ElementId, id: &ElementId) -> bool {
        if self.property_index(task, id).is_some() {
            return self.can_add_property(task) && !self.parameter_linked(id);
        }
        self.removable_parameter(task, id).is_ok()
    }

    pub fn changed_parameter(
        &self,
        task: &ElementId,
        id: &ElementId,
        change: crate::ParameterChange<'_>,
    ) -> Result<Self, Reject> {
        if let Some(index) = self.property_index(task, id) {
            return self.change_property(task, index, change);
        }
        let spec = if matches!(change, crate::ParameterChange::Remove) {
            self.removable_parameter(task, id)?
        } else {
            self.parameter_spec(task, id)?
        };
        let updated = spec.changed(id, change)?;
        let mut next = self.clone();
        let io = Arc::make_mut(&mut next.io);
        if let Some(value) = updated {
            io.insert(task.clone(), value);
        } else {
            io.remove(task);
        }
        if matches!(change, crate::ParameterChange::Collection(_)) {
            next.check_item_types()?;
        }
        Ok(next)
    }
}
