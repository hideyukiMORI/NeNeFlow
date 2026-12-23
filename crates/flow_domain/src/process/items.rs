use super::{Arc, BTreeMap, ElementId, Process};
use crate::{
    DataItem, DiagramRejection as Reject, ItemKind, ItemSlot as Slot, RootDefinition as Root,
};

mod editing;

impl Process {
    pub fn item_types(&self) -> impl Iterator<Item = (&ElementId, ItemKind, bool)> {
        self.roots.iter().filter_map(|r| {
            if let Some((id, crate::DefinitionValue::Item(kind, collection))) =
                crate::DefinitionValue::project(r)
            {
                Some((id, kind, collection))
            } else {
                None
            }
        })
    }

    pub fn store_slots(&self) -> impl Iterator<Item = Slot<'_>> {
        self.roots.iter().filter_map(|r| {
            if let Root::Store {
                id,
                name,
                attributes,
            } = r
            {
                Some(Slot::Store(
                    id,
                    name.as_deref(),
                    attributes.subject.as_ref(),
                ))
            } else {
                None
            }
        })
    }

    pub fn page_slots(&self) -> impl Iterator<Item = Slot<'_>> {
        let data = self.data().iter().map(|d| match d {
            DataItem::Object { .. } => Slot::Object(d),
            DataItem::Reference { target, .. } => Slot::Reference(d, target),
        });
        let io = self.io.iter().flat_map(|(task, spec)| {
            spec.inputs()
                .iter()
                .map(move |p| Slot::Input(task, p))
                .chain(spec.outputs().iter().map(move |p| Slot::Output(task, p)))
        });
        let properties = self
            .properties
            .iter()
            .flat_map(|(task, list)| list.iter().map(move |p| Slot::Property(task, p)));
        data.chain(io).chain(properties)
    }

    fn slots(&self) -> impl Iterator<Item = Slot<'_>> {
        self.store_slots()
            .chain(self.diagrams().flat_map(Self::page_slots))
    }

    pub fn item_usage(&self) -> BTreeMap<&ElementId, usize> {
        let mut counts = BTreeMap::new();
        for id in self.slots().filter_map(Slot::subject) {
            *counts.entry(id).or_default() += 1;
        }
        counts
    }

    /// すべてのルート宣言を集めてから、独立図や前方参照も含めて照合する。
    pub(super) fn check_item_types(&self) -> Result<(), Reject> {
        let mut types = BTreeMap::new();
        for (id, _, collection) in self.item_types() {
            if types.insert(id, collection).is_some() {
                return Err(Reject::InvalidTarget);
            }
        }
        for slot in self.slots() {
            if let Some(id) = slot.subject() {
                let actual = types.get(id).ok_or(Reject::InvalidTarget)?;
                if slot.collection().is_some_and(|v| v != *actual) {
                    return Err(Reject::InvalidTarget);
                }
            }
        }
        Ok(())
    }
}
