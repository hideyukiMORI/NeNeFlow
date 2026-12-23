use super::{Element, StartTag, XmlFailure, XmlRejection, attribute};
use alloc::collections::BTreeMap;
use flow_domain::{CallKind, ElementId, FlowNode};
use xml::common::TextPosition;

pub(super) struct Calls {
    targets: BTreeMap<ElementId, CallKind>,
    pending: BTreeMap<ElementId, ElementId>,
}

impl Calls {
    pub(super) fn new() -> Self {
        Self {
            targets: BTreeMap::new(),
            pending: BTreeMap::new(),
        }
    }
    pub(super) fn register_global(&mut self, root: &flow_domain::RootDefinition) {
        if let Some((id, kind)) = root.global_call() {
            self.targets.insert(id.clone(), kind);
        }
    }
    pub(super) fn record(
        &mut self,
        tag: &StartTag<'_>,
        id: Option<&ElementId>,
    ) -> Result<(), XmlRejection> {
        let Some(id) = id else {
            return Ok(());
        };
        let kind = match (tag.depth, tag.name.local_name.as_str()) {
            (2, "process") => CallKind::Process,
            (_, "callActivity") => {
                if let Some(value) = attribute(tag.attrs, "calledElement") {
                    let key = ElementId::parse(value).map_err(|_| XmlRejection::InvalidTarget)?;
                    self.pending.insert(id.clone(), key);
                }
                return Ok(());
            }
            _ => return Ok(()),
        };
        self.targets.insert(id.clone(), kind);
        Ok(())
    }
    pub(super) fn targets(&self) -> impl Iterator<Item = (ElementId, CallKind)> + '_ {
        self.targets.iter().map(|(id, k)| (id.clone(), *k))
    }
    pub(super) fn share(&mut self, targets: &BTreeMap<ElementId, CallKind>) {
        for id in self.pending.values() {
            if let Some(kind) = targets.get(id) {
                self.targets.insert(id.clone(), *kind);
            }
        }
    }
    pub(super) fn resolve(
        &self,
        nodes: &mut [FlowNode],
        ids: &mut BTreeMap<ElementId, Element>,
        at: TextPosition,
    ) -> Result<(), XmlFailure> {
        if self.pending.is_empty() {
            return Ok(());
        }
        for n in nodes {
            if let Some(key) = self.pending.get(n.id()) {
                let kind = self
                    .targets
                    .get(key)
                    .ok_or(XmlFailure::at(XmlRejection::InvalidTarget, at))?;
                n.set_call(*kind, key.clone());
                ids.insert(n.id().clone(), Element::Node(n.kind()));
            }
        }
        Ok(())
    }
}
