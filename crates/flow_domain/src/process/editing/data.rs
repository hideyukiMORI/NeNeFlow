use super::{Process, Reject};
use crate::{Bounds, DataItem, DataPlacement, DataState, DataTarget, ElementId, NodeKind};
use alloc::sync::Arc;

impl Process {
    fn check_data_edit(&self) -> Result<(), Reject> {
        if self.id().is_none()
            || self.is_review_only()
            || self.names_only()
            || self.collaboration_scope().is_some()
        {
            return Err(Reject::InvalidTarget);
        }
        Ok(())
    }

    fn check_data_position(&self, bounds: &Bounds) -> Result<(), Reject> {
        self.check_data_edit()?;
        if self.nodes().iter().any(|n| {
            matches!(n.kind(), NodeKind::SubProcess | NodeKind::Pool)
                && n.parent().is_none()
                && n.bounds().is_some_and(|b| b.overlaps(bounds))
        }) {
            return Err(Reject::InvalidTarget);
        }
        Ok(())
    }

    pub fn placed_data(
        &self,
        (object, reference): (ElementId, ElementId),
        data: DataPlacement<'_>,
    ) -> Result<Self, Reject> {
        let (width, height) = DataPlacement::SIZE;
        let bounds = Bounds::new(data.x, data.y, width, height)?;
        self.check_data_position(&bounds)?;
        for id in [&object, &reference] {
            self.check_new_id(id).map_err(Reject::DuplicateId)?;
        }
        if object == reference {
            return Err(Reject::DuplicateId(crate::DuplicateId));
        }
        let mut items = self.data().to_vec();
        items.push(DataItem::Object {
            id: object.clone(),
            name: data.name.map(Into::into),
            collection: data.collection.then_some(true),
            state: None,
        });
        items.push(DataItem::Reference {
            id: reference,
            name: data.name.map(Into::into),
            target: DataTarget::Object(object),
            bounds,
            label: None,
            state: data.state.map(|name| DataState {
                id: None,
                name: Some(name.into()),
            }),
        });
        Ok(self.clone().with_data(items))
    }

    pub(super) fn data_index(&self, id: &ElementId) -> Option<usize> {
        self.data().iter().position(|item| item.id() == id)
    }

    fn object_index(&self, index: usize) -> Result<usize, Reject> {
        self.check_data_edit()?;
        let DataItem::Reference {
            target: DataTarget::Object(id),
            ..
        } = &self.data[index]
        else {
            return Err(Reject::InvalidTarget);
        };
        self.object_indices
            .get(id)
            .copied()
            .ok_or(Reject::InvalidTarget)
    }

    pub(super) fn moved_data(&self, index: usize, x: f64, y: f64) -> Result<Self, Reject> {
        self.object_index(index)?;
        let mut next = self.clone();
        let DataItem::Reference { bounds, label, .. } = &mut Arc::make_mut(&mut next.data)[index]
        else {
            return Err(Reject::InvalidTarget);
        };
        let new = Bounds::new(x, y, bounds.width(), bounds.height())?;
        self.check_data_position(&new)?;
        if let Some(l) = label {
            *l = l.shifted(x - bounds.origin().x(), y - bounds.origin().y())?;
        }
        *bounds = new;
        Ok(next)
    }

    pub fn data_reference_count(&self, object: &ElementId) -> usize {
        self.data()
            .iter()
            .filter(|item| {
                matches!(item,
                    DataItem::Reference { target: DataTarget::Object(key), .. } if key == object
                )
            })
            .count()
    }

    fn editable_data(&self, id: &ElementId) -> Result<(usize, usize), Reject> {
        let index = self.data_index(id).ok_or(Reject::InvalidTarget)?;
        Ok((index, self.object_index(index)?))
    }

    pub fn can_edit_data(&self, id: &ElementId) -> bool {
        self.editable_data(id).is_ok()
    }

    pub fn with_data_state(&self, id: &ElementId, name: Option<&str>) -> Result<Self, Reject> {
        let (index, _) = self.editable_data(id)?;
        let name = name.filter(|s| !s.trim().is_empty());
        if self.data[index].state_name() == name {
            return Ok(self.clone());
        }
        let mut next = self.clone();
        let DataItem::Reference { state, .. } = &mut Arc::make_mut(&mut next.data)[index] else {
            return Err(Reject::InvalidTarget);
        };
        let id = state.take().and_then(|s| s.id);
        *state = (id.is_some() || name.is_some()).then(|| DataState {
            id,
            name: name.map(Into::into),
        });
        Ok(next)
    }

    pub fn with_collection(&self, id: &ElementId, value: bool) -> Result<Self, Reject> {
        let (_, object) = self.editable_data(id)?;
        if self.data_reference_count(self.data[object].id()) != 1 {
            return Err(Reject::InvalidTarget);
        }
        if self.data[object].is_collection() == value {
            return Ok(self.clone());
        }
        let mut next = self.clone();
        let DataItem::Object { collection, .. } = &mut Arc::make_mut(&mut next.data)[object] else {
            return Err(Reject::InvalidTarget);
        };
        *collection = value.then_some(true);
        Ok(next)
    }

    fn paired_object(&self, index: usize, object: usize) -> bool {
        let DataItem::Object { id, name, .. } = &self.data[object] else {
            return false;
        };
        let DataItem::Reference { name: alias, .. } = &self.data[index] else {
            return false;
        };
        name == alias && self.data_reference_count(id) == 1
    }

    pub fn can_rename_data(&self, id: &ElementId) -> bool {
        self.data_index(id)
            .is_some_and(|index| self.rename_pair(index).is_ok())
    }

    fn rename_pair(&self, index: usize) -> Result<Option<usize>, Reject> {
        let object = self.object_index(index)?;
        if self.paired_object(index, object) {
            return Ok(Some(object));
        }
        if self.data_definition_name(&self.data[index]).is_some() {
            return Err(Reject::InvalidTarget);
        }
        Ok(None)
    }

    pub(super) fn renamed_data(&self, index: usize, value: Option<&str>) -> Result<Self, Reject> {
        let pair = self.rename_pair(index)?;
        let mut next = self.clone();
        let items = Arc::make_mut(&mut next.data);
        if let Some(object) = pair
            && let DataItem::Object { name, .. } = &mut items[object]
        {
            *name = value.map(Into::into);
        }
        if let DataItem::Reference { name, .. } = &mut items[index] {
            *name = value.map(Into::into);
        }
        Ok(next)
    }

    pub(super) fn removed_data(&self, index: usize) -> Result<Self, Reject> {
        let object = self.object_index(index)?;
        let paired = self.paired_object(index, object) && self.data[object].state().is_none();
        let mut items = self.data().to_vec();
        items.remove(index);
        if paired {
            items.remove(object - usize::from(object > index));
        }
        Ok(self.clone().with_data(items))
    }
}
