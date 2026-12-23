use super::{Process, Reject};
use crate::{Bounds, DataItem, DataPlacement, DataState, DataTarget, ElementId, NodeKind};
use alloc::sync::Arc;
mod reference_source;
use reference_source::ReferenceSource;

impl Process {
    pub(super) fn check_data_edit(&self) -> Result<(), Reject> {
        if !self.data_links().is_empty() {
            return Err(Reject::InvalidTarget);
        }
        self.check_data_scope()
    }

    pub(crate) fn check_data_scope(&self) -> Result<(), Reject> {
        if self.id().is_none()
            || self.is_review_only()
            || self.has_nested_content()
            || self.collaboration_scope().is_some()
        {
            return Err(Reject::InvalidTarget);
        }
        Ok(())
    }

    pub(super) fn check_root_position(&self, bounds: &Bounds) -> Result<(), Reject> {
        self.check_data_scope()?;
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
        self.check_data_edit()?;
        self.placed_reference(ReferenceSource::New(object), reference, data)
    }

    pub fn placed_store(
        &self,
        reference: ElementId,
        name: Option<&str>,
        (x, y): (f64, f64),
    ) -> Result<Self, Reject> {
        self.check_data_edit()?;
        self.placed_reference(
            ReferenceSource::Store,
            reference,
            DataPlacement {
                name,
                x,
                y,
                state: None,
                collection: false,
            },
        )
    }

    pub fn placed_object_reference(
        &self,
        object: &ElementId,
        reference: ElementId,
        (name, x, y): (Option<&str>, f64, f64),
    ) -> Result<Self, Reject> {
        self.object_index(object)?;
        self.placed_reference(
            ReferenceSource::Existing(object.clone()),
            reference,
            DataPlacement {
                name,
                x,
                y,
                state: None,
                collection: false,
            },
        )
    }

    fn placed_reference(
        &self,
        source: ReferenceSource,
        reference: ElementId,
        data: DataPlacement<'_>,
    ) -> Result<Self, Reject> {
        let (width, height) = if !matches!(source, ReferenceSource::Store) {
            DataPlacement::SIZE
        } else {
            DataPlacement::STORE_SIZE
        };
        let bounds = Bounds::new(data.x, data.y, width, height)?;
        self.check_root_position(&bounds)?;
        self.check_new_id(&reference).map_err(Reject::DuplicateId)?;
        let mut items = self.data().to_vec();
        let target = match source {
            ReferenceSource::Store => DataTarget::Store(None),
            ReferenceSource::Existing(id) => DataTarget::Object(id),
            ReferenceSource::New(id) => {
                self.check_new_id(&id).map_err(Reject::DuplicateId)?;
                if id == reference {
                    return Err(Reject::DuplicateId(crate::DuplicateId));
                }
                items.push(DataItem::Object {
                    subject: None,
                    id: id.clone(),
                    name: data.name.map(Into::into),
                    collection: data.collection.then_some(true),
                    state: None,
                });
                DataTarget::Object(id)
            }
        };
        items.push(DataItem::Reference {
            subject: None,
            id: reference,
            name: data.name.map(Into::into),
            target,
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

    /// 有効なストア参照はプロセス直下のオブジェクト定義を持たない。
    fn checked_target(&self, index: usize) -> Result<Option<usize>, Reject> {
        self.check_data_edit()?;
        self.reference_target(index)
    }

    pub(super) fn reference_target(&self, index: usize) -> Result<Option<usize>, Reject> {
        let DataItem::Reference { target, .. } = &self.data[index] else {
            return Err(Reject::InvalidTarget);
        };
        match target {
            DataTarget::Object(id) => self
                .object_indices
                .get(id)
                .copied()
                .map(Some)
                .ok_or(Reject::InvalidTarget),
            DataTarget::Store(key) => self.check_store(key.as_ref()).map(|()| None),
        }
    }

    fn check_store(&self, key: Option<&ElementId>) -> Result<(), Reject> {
        if key.is_some_and(|id| !self.store_ids().any(|k| k == id)) {
            return Err(Reject::InvalidTarget);
        }
        Ok(())
    }

    pub fn can_manage_stores(&self) -> bool {
        self.check_data_edit().is_ok() && self.store_ids().next().is_some()
    }

    pub fn store_reference_counts(&self) -> alloc::collections::BTreeMap<&ElementId, usize> {
        let mut counts = alloc::collections::BTreeMap::new();
        for item in self.data() {
            if let DataItem::Reference {
                target: DataTarget::Store(Some(key)),
                ..
            } = item
            {
                *counts.entry(key).or_insert(0) += 1;
            }
        }
        counts
    }

    fn store_root(&self, id: &ElementId) -> Result<usize, Reject> {
        self.check_data_edit()?;
        self.roots
            .iter()
            .position(|root| root.store_id() == Some(id))
            .ok_or(Reject::InvalidTarget)
    }

    pub fn renamed_store(&self, id: &ElementId, value: Option<&str>) -> Result<Self, Reject> {
        let index = self.store_root(id)?;
        let mut next = self.clone();
        let crate::RootDefinition::Store { name, .. } = &mut Arc::make_mut(&mut next.roots)[index]
        else {
            return Err(Reject::InvalidTarget);
        };
        if name.as_deref().unwrap_or("") != value.unwrap_or("") {
            *name = value.filter(|s| !s.trim().is_empty()).map(Into::into);
        }
        Ok(next)
    }

    pub fn with_store_attribute(
        &self,
        id: &ElementId,
        field: crate::StoreField<'_>,
    ) -> Result<Self, Reject> {
        let index = self.store_root(id)?;
        let mut next = self.clone();
        let crate::RootDefinition::Store { attributes, .. } =
            &mut Arc::make_mut(&mut next.roots)[index]
        else {
            return Err(Reject::InvalidTarget);
        };
        match field {
            crate::StoreField::Capacity(value) => {
                *attributes = attributes
                    .clone()
                    .with_capacity(value)
                    .ok_or(Reject::InvalidTarget)?
            }
            crate::StoreField::Unlimited(value) => attributes.unlimited = value,
            crate::StoreField::StateName(name) => DataState::rename(&mut attributes.state, name),
        }
        Ok(next)
    }

    pub fn removed_store(&self, id: &ElementId) -> Result<Self, Reject> {
        let index = self.store_root(id)?;
        if self.store_reference_counts().contains_key(id) {
            return Err(Reject::InvalidTarget);
        }
        let (before, after) = self.root_definitions();
        let (mut before, mut after) = (before.to_vec(), after.to_vec());
        if index < before.len() {
            before.remove(index);
        } else {
            after.remove(index - before.len());
        }
        Ok(self.clone().with_roots(before, after))
    }

    fn store_index(&self, id: &ElementId) -> Result<usize, Reject> {
        let (index, object) = self.editable_data(id)?;
        if object.is_some() {
            return Err(Reject::InvalidTarget);
        }
        Ok(index)
    }

    fn assign_store(&mut self, index: usize, store: Option<ElementId>) -> Result<(), Reject> {
        let DataItem::Reference {
            target: DataTarget::Store(current),
            ..
        } = &mut Arc::make_mut(&mut self.data)[index]
        else {
            return Err(Reject::InvalidTarget);
        };
        *current = store;
        Ok(())
    }

    pub fn with_store_target(
        &self,
        id: &ElementId,
        store: Option<&ElementId>,
    ) -> Result<Self, Reject> {
        let index = self.store_index(id)?;
        self.check_store(store)?;
        let mut next = self.clone();
        next.assign_store(index, store.cloned())?;
        Ok(next)
    }

    pub fn with_new_store(
        &self,
        id: &ElementId,
        store: ElementId,
        name: &str,
    ) -> Result<Self, Reject> {
        let index = self.store_index(id)?;
        if name.trim().is_empty() {
            return Err(Reject::InvalidTarget);
        }
        self.check_new_id(&store).map_err(Reject::DuplicateId)?;
        let mut next = self.clone();
        Arc::make_mut(&mut next.roots).push(crate::RootDefinition::Store {
            id: store.clone(),
            attributes: crate::StoreAttributes::EMPTY,
            name: Some(name.into()),
        });
        next.assign_store(index, Some(store))?;
        Ok(next)
    }

    pub(super) fn moved_data(&self, index: usize, x: f64, y: f64) -> Result<Self, Reject> {
        self.checked_target(index)?;
        let mut next = self.clone();
        let DataItem::Reference { bounds, label, .. } = &mut Arc::make_mut(&mut next.data)[index]
        else {
            return Err(Reject::InvalidTarget);
        };
        let new = Bounds::new(x, y, bounds.width(), bounds.height())?;
        self.check_root_position(&new)?;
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

    fn editable_data(&self, id: &ElementId) -> Result<(usize, Option<usize>), Reject> {
        let index = self.data_index(id).ok_or(Reject::InvalidTarget)?;
        Ok((index, self.checked_target(index)?))
    }

    pub fn can_edit_data(&self, id: &ElementId) -> bool {
        self.editable_data(id).is_ok()
    }

    fn state_index(&self, id: &ElementId) -> Result<usize, Reject> {
        self.check_data_scope()?;
        let index = self.data_index(id).ok_or(Reject::InvalidTarget)?;
        if self.reference_target(index)?.is_none() {
            self.check_data_edit()?;
        }
        Ok(index)
    }
    pub fn can_set_data_state(&self, id: &ElementId) -> bool {
        self.state_index(id).is_ok()
    }
    pub fn with_data_state(&self, id: &ElementId, name: Option<&str>) -> Result<Self, Reject> {
        let index = self.state_index(id)?;
        let mut next = self.clone();
        let DataItem::Reference { state, .. } = &mut Arc::make_mut(&mut next.data)[index] else {
            return Err(Reject::InvalidTarget);
        };
        DataState::rename(state, name);
        Ok(next)
    }

    pub fn with_collection(&self, id: &ElementId, value: bool) -> Result<Self, Reject> {
        let (_, object) = self.editable_data(id)?;
        let object = object.ok_or(Reject::InvalidTarget)?;
        if self.data_reference_count(self.data[object].id()) != 1 {
            return Err(Reject::InvalidTarget);
        }
        if self.data[object].is_collection() == value {
            return Ok(self.clone());
        }
        self.changed_object(
            self.data[object].id(),
            crate::ObjectField::Collection(value.then_some(true)),
        )
    }

    fn object_index(&self, id: &ElementId) -> Result<usize, Reject> {
        self.check_data_scope()?;
        self.object_indices
            .get(id)
            .copied()
            .ok_or(Reject::InvalidTarget)
    }

    pub fn can_change_object(&self, id: &ElementId) -> bool {
        self.object_index(id).is_ok()
    }

    pub fn changed_object(
        &self,
        id: &ElementId,
        field: crate::ObjectField<'_>,
    ) -> Result<Self, Reject> {
        use crate::ObjectField;
        let index = self.object_index(id)?;
        let mut next = self.clone();
        let DataItem::Object {
            name,
            collection,
            state,
            ..
        } = &mut Arc::make_mut(&mut next.data)[index]
        else {
            return Err(Reject::InvalidTarget);
        };
        match field {
            ObjectField::Name(value) => *name = value.map(Into::into),
            ObjectField::StateName(value) => DataState::rename(state, value),
            ObjectField::Collection(value) => {
                *collection = value;
                next.check_item_types()?;
            }
        }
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
        let Some(object) = self.checked_target(index)? else {
            return Ok(None);
        };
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
        let paired = self.checked_target(index)?.filter(|&object| {
            self.paired_object(index, object)
                && self.data[object].state().is_none()
                && self.data[object].subject().is_none()
        });
        let mut items = self.data().to_vec();
        items.remove(index);
        if let Some(object) = paired {
            items.remove(object - usize::from(object > index));
        }
        Ok(self.clone().with_data(items))
    }
}
