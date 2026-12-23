use super::{Arc, DataItem, ElementId, ItemKind, Process, Reject, Root};

impl Process {
    pub fn can_assign_items(&self) -> bool {
        self.check_data_scope().is_ok()
    }

    pub fn created_item(
        &self,
        id: ElementId,
        kind: ItemKind,
        collection: bool,
    ) -> Result<Self, Reject> {
        self.check_new_id(&id).map_err(Reject::DuplicateId)?;
        let mut next = self.clone();
        Arc::make_mut(&mut next.roots).push(Root::Item {
            id,
            kind: Some(kind),
            collection: Some(collection),
        });
        Ok(next)
    }

    pub fn removed_item(&self, id: &ElementId) -> Result<Self, Reject> {
        if !self.item_types().any(|(key, ..)| key == id)
            || self.slots().any(|s| s.subject() == Some(id))
        {
            return Err(Reject::InvalidTarget);
        }
        let (before, after) = self.root_definitions();
        let keep = |items: &[Root]| {
            items
                .iter()
                .filter(|r| !matches!(r, Root::Item {id:key,..} if key == id))
                .cloned()
                .collect()
        };
        Ok(self.clone().with_roots(keep(before), keep(after)))
    }

    pub fn assigned_item(
        &self,
        page: Option<&ElementId>,
        target: &ElementId,
        subject: Option<&ElementId>,
    ) -> Result<Self, Reject> {
        let mut next = self.clone();
        if self.store_ids().any(|key| key == target) {
            for root in Arc::make_mut(&mut next.roots) {
                if let Root::Store { id, attributes, .. } = root
                    && id == target
                {
                    attributes.subject = subject.cloned();
                }
            }
        } else {
            let owner = if let Some(id) = page {
                Arc::make_mut(&mut next.pages)
                    .iter_mut()
                    .find(|p| p.id() == Some(id))
                    .ok_or(Reject::InvalidTarget)?
            } else {
                &mut next
            };
            owner.set_page_subject(target, subject)?;
        }
        next.check_item_types()?;
        Ok(next)
    }

    fn set_page_subject(
        &mut self,
        target: &ElementId,
        subject: Option<&ElementId>,
    ) -> Result<(), Reject> {
        if let Some(index) = self.data.iter().position(|item| item.id() == target) {
            let (DataItem::Object { subject: slot, .. }
            | DataItem::Reference { subject: slot, .. }) =
                &mut Arc::make_mut(&mut self.data)[index];
            *slot = subject.cloned();
            return Ok(());
        }
        if let Some(property) = Arc::make_mut(&mut self.properties)
            .values_mut()
            .flatten()
            .find(|p| &p.id == target)
        {
            property.subject = subject.cloned();
            return Ok(());
        }
        let parameter = Arc::make_mut(&mut self.io)
            .values_mut()
            .find_map(|s| s.parameter_mut(target))
            .ok_or(Reject::InvalidTarget)?;
        parameter.subject = subject.cloned();
        Ok(())
    }
}
