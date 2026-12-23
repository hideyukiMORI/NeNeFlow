use super::{
    ElementId, ReferenceIndex, StartTag, TextPosition, XmlFailure, attribute, check_request,
};
use alloc::{collections::BTreeSet, string::String, vec::Vec};
use flow_domain::{DataItem, DataTarget};

mod kind;
use kind::Kind;
pub(super) struct Pending {
    id: ElementId,
    name: Option<String>,
    subject: Option<ElementId>,
    kind: Kind,
    state: Option<flow_domain::DataState>,
}
impl Pending {
    pub(super) fn child(&mut self, tag: &StartTag<'_>) -> Option<()> {
        if tag.depth != 4
            || tag.name.namespace.as_deref() != Some(super::MODEL)
            || tag.name.local_name != "dataState"
            || self.state.is_some()
        {
            return None;
        }
        self.state = Some(super::data_links::read_state(tag)?);
        Some(())
    }
}
impl ReferenceIndex {
    pub(super) fn close_data(&mut self, depth: usize) {
        if depth == 3
            && let Some(item) = self.open_data.take()
        {
            self.data.push(item);
        }
        self.data_links.close(depth);
    }

    pub(super) fn record_data(
        &mut self,
        tag: &StartTag<'_>,
        key: Option<&ElementId>,
    ) -> Option<()> {
        self.process?;
        let id = key?;
        let attr = |k| attribute(tag.attrs, k);
        let kind = match (tag.depth, tag.name.local_name.as_str()) {
            (3, "dataObject") => {
                let collection = match attr("isCollection") {
                    None => None,
                    Some("true") => Some(true),
                    Some("false") => Some(false),
                    Some(_) => return None,
                };
                Kind::Object(collection)
            }
            (3, "dataObjectReference") => Kind::Reference(DataTarget::Object(
                ElementId::parse(attr("dataObjectRef")?).ok()?,
            )),
            (3, "dataStoreReference") => Kind::Reference(DataTarget::Store(
                attr("dataStoreRef")
                    .map(ElementId::parse)
                    .transpose()
                    .ok()?,
            )),
            _ => return None,
        };
        let subject = super::subject(tag)?;
        self.declaration_order.push(id.clone());
        if matches!(kind, Kind::Reference(..)) {
            self.data_links.reference(id, self.scopes.ordinal());
        }
        self.open_data = Some(Pending {
            id: id.clone(),
            name: attr("name").map(String::from),
            kind,
            subject,
            state: None,
        });
        Some(())
    }

    pub(super) fn take_data(
        &mut self,
        cancelled: &dyn Fn() -> bool,
        position: TextPosition,
    ) -> Result<(Vec<DataItem>, Vec<flow_domain::DataLink>), XmlFailure> {
        let mut links = self
            .data_links
            .resolve(&self.shapes, &mut self.edges, cancelled)?;
        let data = self.take_items(cancelled, position)?;
        if !links.is_empty() {
            let kept: BTreeSet<_> = data.iter().map(DataItem::id).collect();
            let before = links.len();
            links.retain(|link| kept.contains(&link.data));
            self.diagram += before - links.len();
        }
        if !self.scopes.multiple() {
            self.model -= self.data_links.resolved_count(&links);
        }
        Ok((data, links))
    }

    fn take_items(
        &mut self,
        cancelled: &dyn Fn() -> bool,
        position: TextPosition,
    ) -> Result<Vec<DataItem>, XmlFailure> {
        let stores: BTreeSet<_> = self
            .before_roots
            .iter()
            .chain(&self.after_roots)
            .filter_map(flow_domain::RootDefinition::store_id)
            .collect();
        let entries = core::mem::take(&mut self.data);
        let objects: BTreeSet<_> = entries
            .iter()
            .filter_map(|d| match d.kind {
                Kind::Object(..) => Some(d.id.clone()),
                Kind::Reference(..) => None,
            })
            .collect();
        let mut data = Vec::with_capacity(entries.len());
        for entry in entries {
            check_request(cancelled, position)?;
            let Pending {
                id,
                name,
                kind,
                subject,
                state,
            } = entry;
            match kind {
                Kind::Object(collection) => data.push(DataItem::Object {
                    id,
                    name,
                    collection,
                    subject,
                    state,
                }),
                Kind::Reference(target) => {
                    let resolved = match &target {
                        DataTarget::Object(key) => objects.contains(key),
                        DataTarget::Store(key) => key.as_ref().is_none_or(|k| stores.contains(k)),
                    };
                    if !resolved {
                        continue;
                    }
                    let Some(bounds) = self.shapes.remove(&id).and_then(|s| s.bounds) else {
                        continue;
                    };
                    let label = self.labels.remove(&id);
                    data.push(DataItem::Reference {
                        id,
                        name,
                        target,
                        subject,
                        state,
                        bounds,
                        label,
                    });
                }
            }
        }
        // count_unsupported で集計したうち、図と参照を解決できた要素だけを戻す。
        self.model -= data.len() + data.iter().filter_map(DataItem::state).count();
        Ok(data)
    }
}
