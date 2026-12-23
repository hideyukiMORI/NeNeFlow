use super::{BTreeMap, Process};
use crate::{DataItem, DiagramRejection, RootDefinition};

impl Process {
    /// すべてのルート宣言を集めてから、前方参照も含めて照合する。
    pub(super) fn check_item_types(&self) -> Result<(), DiagramRejection> {
        let mut types = BTreeMap::new();
        for root in self.roots.iter() {
            if let RootDefinition::Item { id, collection, .. } = root
                && types.insert(id, collection.unwrap_or(false)).is_some()
            {
                return Err(DiagramRejection::InvalidTarget);
            }
        }
        let check = |subject: Option<&crate::ElementId>, expected: Option<bool>| {
            let Some(id) = subject else { return Ok(()) };
            let actual = types.get(id).ok_or(DiagramRejection::InvalidTarget)?;
            if expected.is_some_and(|v| v != *actual) {
                return Err(DiagramRejection::InvalidTarget);
            }
            Ok(())
        };
        for item in self.data() {
            let expected = match item {
                DataItem::Object { .. } => Some(item.is_collection()),
                DataItem::Reference { .. } => None,
            };
            check(item.subject(), expected)?;
        }
        for root in self.roots.iter() {
            if let RootDefinition::Store { attributes, .. } = root {
                check(attributes.subject.as_ref(), None)?;
            }
        }
        for p in self.properties.values().flatten() {
            check(p.subject.as_ref(), None)?;
        }
        for p in self
            .io
            .values()
            .flat_map(|spec| spec.inputs().iter().chain(spec.outputs()))
        {
            check(p.subject.as_ref(), Some(p.collection.unwrap_or(false)))?;
        }
        Ok(())
    }
}
