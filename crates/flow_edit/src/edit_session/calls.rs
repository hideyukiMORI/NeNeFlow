use super::{Edit, EditRejection, EditSession, ElementId, Ids, Process};
use flow_domain::{CallTarget, DiagramRejection as Reject};

impl EditSession {
    pub(super) fn message(
        &self,
        page: Option<&ElementId>,
        (node, target): (&ElementId, flow_domain::MessageTarget<'_>),
        ids: &mut Ids,
    ) -> Result<Process, EditRejection> {
        use flow_domain::MessageTarget as Target;
        Ok(match target {
            Target::Create(name) => {
                let id = ids.message()?;
                self.process
                    .created_message(id.clone(), name)?
                    .assigned_message(page, node, Some(&id))?
            }
            Target::Existing(id) => self.process.assigned_message(page, node, Some(id))?,
            Target::Clear => self.process.assigned_message(page, node, None)?,
        })
    }
    pub(super) fn on_page(
        &self,
        id: &ElementId,
        edit: Edit<'_>,
        ids: &mut Ids,
    ) -> Result<Process, EditRejection> {
        let page = self
            .process
            .diagrams()
            .skip(1)
            .find(|p| p.id() == Some(id))
            .ok_or(Reject::InvalidTarget)?;
        if let Edit::Item(change) = edit {
            return self.item(Some(id), change, ids);
        }
        if let Edit::SetMessage { node, target } = edit {
            return self.message(Some(id), (node, target), ids);
        }
        if let Edit::RemoveMessage(key) = edit {
            return Ok(self.process.removed_message(key)?);
        }
        if matches!(edit, Edit::OnPage(..) | Edit::StartCommunication) {
            return Err(EditRejection::ReadOnly);
        }
        if matches!(edit, Edit::PlaceCall { .. } | Edit::AssignCall { .. }) {
            if page.names_only() {
                return Err(EditRejection::ReadOnly);
            }
            return self.call(Some(id), edit, ids);
        }
        let mut child = Self::resume(page.clone()).ok_or(EditRejection::ReadOnly)?;
        let collection = matches!(
            edit,
            Edit::SetCollection { .. }
                | Edit::ChangeObject {
                    field: flow_domain::ObjectField::Collection(_),
                    ..
                }
                | Edit::ChangeParameter {
                    change: flow_domain::ParameterChange::Collection(_),
                    ..
                }
        );
        if collection {
            let (before, after) = self.process.root_definitions();
            let items = before
                .iter()
                .chain(after)
                .filter(|r| matches!(r, flow_domain::RootDefinition::Item { .. }))
                .cloned()
                .collect();
            child.process = child.process.with_roots(items, alloc::vec::Vec::new());
        }
        child.ids = ids.clone();
        let result = child.apply(edit)?;
        *ids = result.ids;
        let mut updated = result.process;
        if collection {
            updated = updated.with_roots(alloc::vec::Vec::new(), alloc::vec::Vec::new());
        }
        Ok(self.process.replaced_page(updated)?)
    }

    pub(super) fn call(
        &self,
        page: Option<&ElementId>,
        edit: Edit<'_>,
        ids: &mut Ids,
    ) -> Result<Process, EditRejection> {
        let (target, position, reassign) = if let Edit::PlaceCall { target, x, y } = edit {
            (target, Some((x, y)), None)
        } else if let Edit::AssignCall { id, target } = edit {
            (target, None, Some(id))
        } else {
            return Err(EditRejection::ReadOnly);
        };
        let (document, key) = match target {
            CallTarget::Create(kind, name) => {
                let id = ids.target(kind)?;
                (self.process.created_target(id.clone(), kind, name)?, id)
            }
            CallTarget::Existing(id) => (self.process.clone(), id.clone()),
        };
        let target = document
            .call_targets()
            .find(|(id, ..)| **id == key)
            .ok_or(Reject::InvalidTarget)?;
        let owner = if let Some(id) = page {
            document
                .diagrams()
                .skip(1)
                .find(|p| p.id() == Some(id))
                .ok_or(Reject::InvalidTarget)?
        } else {
            &document
        };
        let changed = if let Some(xy) = position {
            owner.placed_call(ids.call()?, xy, target)?
        } else {
            owner.assigned_call(reassign.ok_or(Reject::InvalidTarget)?, target.0, target.1)?
        };
        if page.is_some() {
            return Ok(document.replaced_page(changed)?);
        }
        changed.check_edit_rules()?;
        Ok(changed)
    }
}
