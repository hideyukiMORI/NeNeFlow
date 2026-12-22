use super::{Edge, ElementId, MODEL, Shape, StartTag, XmlFailure, attribute, check_request};
use alloc::{collections::BTreeMap, vec::Vec};
use flow_domain::DataLink;
mod pending;
use pending::Pending;

pub(super) struct DataLinks {
    references: BTreeMap<ElementId, usize>,
    slots: BTreeMap<ElementId, (ElementId, Option<bool>)>,
    spec: Option<(usize, ElementId)>,
    open: Option<Pending>,
    pending: Vec<Pending>,
}
impl DataLinks {
    pub(super) fn new() -> Self {
        Self {
            references: BTreeMap::new(),
            slots: BTreeMap::new(),
            spec: None,
            open: None,
            pending: Vec::new(),
        }
    }
    pub(super) fn reference(&mut self, id: &ElementId, ordinal: usize) {
        self.references.insert(id.clone(), ordinal);
    }
    pub(super) fn start(
        &mut self,
        tag: &StartTag<'_>,
        id: Option<&ElementId>,
        owner: (&ElementId, usize),
    ) {
        let name = tag.name.local_name.as_str();
        match (name, id) {
            ("ioSpecification", _) => self.spec = Some((tag.depth, owner.0.clone())),
            ("property", Some(key)) => {
                self.slots.insert(key.clone(), (owner.0.clone(), None));
            }
            ("dataInputAssociation" | "dataOutputAssociation", Some(key)) => {
                self.open = Some(Pending::new(
                    key.clone(),
                    owner,
                    tag.depth,
                    name == "dataInputAssociation",
                ));
            }
            _ => {}
        }
    }
    pub(super) fn child(&mut self, tag: &StartTag<'_>) {
        if let Some(item) = &mut self.open {
            item.child(tag);
        }
        let Some((depth, task)) = &self.spec else {
            return;
        };
        if tag.depth != depth + 1 || tag.name.namespace.as_deref() != Some(MODEL) {
            return;
        }
        let input = match tag.name.local_name.as_str() {
            "dataInput" => true,
            "dataOutput" => false,
            _ => return,
        };
        if let Some(key) = attribute(tag.attrs, "id").and_then(|s| ElementId::parse(s).ok()) {
            self.slots.insert(key, (task.clone(), Some(input)));
        }
    }
    pub(super) fn text(&mut self, value: &str) {
        if let Some(item) = &mut self.open {
            item.text(value);
        }
    }
    pub(super) fn close(&mut self, depth: usize) {
        self.spec.take_if(|(d, _)| *d == depth);
        if let Some(item) = self.open.take_if(|p| p.depth == depth) {
            self.pending.push(item);
        } else if let Some(item) = &mut self.open {
            item.close_child();
        }
    }
    fn endpoints(&self, item: &Pending) -> Option<(ElementId, Option<ElementId>)> {
        let (data, slot) = item.endpoints()?;
        if self.references.get(&data) != Some(&item.scope) {
            return None;
        }
        if let Some(id) = &slot {
            let (task, direction) = self.slots.get(id)?;
            if task != &item.task || direction.is_some_and(|input| input != item.input) {
                return None;
            }
        }
        Some((data, slot))
    }
    pub(super) fn resolve(
        &mut self,
        shapes: &BTreeMap<ElementId, Shape>,
        edges: &mut BTreeMap<ElementId, Edge>,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<DataLink>, XmlFailure> {
        let mut links = Vec::new();
        for item in core::mem::take(&mut self.pending) {
            let Some(edge) = edges.get(&item.id) else {
                continue;
            };
            check_request(cancelled, edge.position)?;
            let Some((data, slot)) = self.endpoints(&item) else {
                continue;
            };
            let (source, target) = if item.input {
                (&data, &item.task)
            } else {
                (&item.task, &data)
            };
            if shapes.contains_key(&item.task)
                && edge.matches(source, target, shapes)
                && let Some(edge) = edges.remove(&item.id)
            {
                links.push(DataLink {
                    id: item.id,
                    task: item.task,
                    data,
                    slot,
                    input: item.input,
                    layout: edge.layout()?,
                });
            }
        }
        Ok(links)
    }
}
