use super::{EditRejection, EditSession, ElementId, Ids, Process};
use flow_domain::ItemChange;

impl EditSession {
    pub(super) fn item(
        &self,
        page: Option<&ElementId>,
        change: ItemChange<'_>,
        ids: &mut Ids,
    ) -> Result<Process, EditRejection> {
        if !self
            .process
            .diagrams()
            .find(|p| page.is_none() || p.id() == page)
            .is_some_and(Process::can_assign_items)
        {
            return Err(EditRejection::ReadOnly);
        }
        Ok(match change {
            ItemChange::Create {
                target,
                kind,
                collection,
            } => {
                let id = ids.item()?;
                let doc = self.process.created_item(id.clone(), kind, collection)?;
                if let Some(key) = target {
                    doc.assigned_item(page, key, Some(&id))?
                } else {
                    doc
                }
            }
            ItemChange::Assign { target, subject } => {
                self.process.assigned_item(page, target, subject)?
            }
            ItemChange::Remove(id) => self.process.removed_item(id)?,
        })
    }
}
