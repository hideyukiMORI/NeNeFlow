use super::{
    ElementId, ReferenceIndex, StartTag, TextPosition, XmlFailure, attribute, check_request,
};
use alloc::{collections::BTreeSet, string::String, vec::Vec};
use flow_domain::DataItem;

pub(super) enum Pending {
    Object(ElementId, Option<String>, bool),
    Reference(ElementId, Option<String>, Option<ElementId>),
}
impl ReferenceIndex {
    pub(super) fn record_data(
        &mut self,
        tag: &StartTag<'_>,
        key: Option<&ElementId>,
    ) -> Option<()> {
        self.process?;
        let id = key?;
        let attr = |k| attribute(tag.attrs, k);
        let name = || attr("name").map(String::from);
        let data = match (tag.depth, tag.name.local_name.as_str()) {
            (3, "dataObject") if matches!(attr("isCollection"), None | Some("false")) => {
                Pending::Object(id.clone(), name(), attr("isCollection").is_some())
            }
            (3, "dataObjectReference") => Pending::Reference(
                id.clone(),
                name(),
                Some(ElementId::parse(attr("dataObjectRef")?).ok()?),
            ),
            (3, "dataStoreReference") if attr("dataStoreRef").is_none() => {
                Pending::Reference(id.clone(), name(), None)
            }
            _ => return None,
        };
        self.declaration_order.push(id.clone());
        self.data.push(data);
        Some(())
    }

    pub(super) fn take_data(
        &mut self,
        cancelled: &dyn Fn() -> bool,
        position: TextPosition,
    ) -> Result<Vec<DataItem>, XmlFailure> {
        let entries = core::mem::take(&mut self.data);
        let objects: BTreeSet<_> = entries
            .iter()
            .filter_map(|d| match d {
                Pending::Object(id, ..) => Some(id.clone()),
                Pending::Reference(..) => None,
            })
            .collect();
        let mut data = Vec::with_capacity(entries.len());
        for entry in entries {
            check_request(cancelled, position)?;
            match entry {
                Pending::Object(id, name, explicit_single) => data.push(DataItem::Object {
                    id,
                    name,
                    explicit_single,
                }),
                Pending::Reference(id, name, object) => {
                    if object.as_ref().is_some_and(|k| !objects.contains(k)) {
                        continue;
                    }
                    let Some(bounds) = self.shapes.remove(&id).and_then(|s| s.bounds) else {
                        continue;
                    };
                    let label = self.labels.remove(&id);
                    data.push(DataItem::Reference {
                        id,
                        name,
                        object,
                        bounds,
                        label,
                    });
                }
            }
        }
        // count_unsupported で集計したうち、図と参照を解決できた要素だけを戻す。
        self.model -= data.len();
        Ok(data)
    }
}
