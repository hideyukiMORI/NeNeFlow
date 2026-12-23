use super::{Edge, ElementId, MODEL, Shape, StartTag, XmlFailure, attribute, check_request};
use alloc::{collections::BTreeMap, vec::Vec};
use flow_domain::{DataLink, IoSpecification};
mod io;
mod pending;
use pending::Pending;

pub(super) fn read_state(tag: &StartTag<'_>) -> Option<flow_domain::DataState> {
    if tag
        .attrs
        .iter()
        .any(|a| a.name.namespace.is_some() || !matches!(a.name.local_name.as_str(), "id" | "name"))
    {
        return None;
    }
    Some(flow_domain::DataState {
        id: attribute(tag.attrs, "id")
            .map(ElementId::parse)
            .transpose()
            .ok()?,
        name: attribute(tag.attrs, "name").map(alloc::string::String::from),
    })
}

pub(super) struct DataLinks {
    pub(super) properties: BTreeMap<ElementId, Vec<flow_domain::DataProperty>>,
    pub(super) specifications: BTreeMap<ElementId, IoSpecification>,
    io: Option<io::Io>,
    property_owner: Option<ElementId>,
    io_count: usize,
    complex: bool,
    other_property_owner: bool,
    references: BTreeMap<ElementId, usize>,
    slots: BTreeMap<ElementId, (ElementId, Option<bool>)>,
    spec: Option<(usize, ElementId)>,
    open: Option<Pending>,
    pending: Vec<Pending>,
}
impl DataLinks {
    pub(super) fn new() -> Self {
        Self {
            properties: BTreeMap::new(),
            specifications: BTreeMap::new(),
            io: None,
            property_owner: None,
            io_count: 0,
            complex: false,
            other_property_owner: false,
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
        owner: (&flow_domain::FlowNode, usize),
    ) {
        let kind = owner.0.kind();
        let owner = (owner.0.id(), owner.1);
        let name = tag.name.local_name.as_str();
        match (name, id) {
            ("ioSpecification", _) => {
                if tag.depth == 4 && kind.supports_task_io() {
                    self.io = Some(io::Io::new(id.cloned()));
                    self.io_count += 1;
                } else {
                    self.complex = true;
                }
                self.spec = Some((tag.depth, owner.0.clone()));
            }
            ("property", Some(key)) => {
                let Some(subject) = super::subject(tag) else {
                    self.complex = true;
                    return;
                };
                self.other_property_owner |= !kind.supports_task_io();
                self.complex |= tag.depth != 4;
                if tag.depth == 4 {
                    self.property_owner = Some(owner.0.clone());
                }
                self.slots.insert(key.clone(), (owner.0.clone(), None));
                self.properties.entry(owner.0.clone()).or_default().push(
                    flow_domain::DataProperty {
                        subject,
                        id: key.clone(),
                        state: None,
                        name: attribute(tag.attrs, "name").map(alloc::string::String::from),
                    },
                );
            }
            ("dataInputAssociation" | "dataOutputAssociation", Some(key)) => {
                self.complex |= tag.depth != 4;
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
    /// count_unsupported で数えた項目、関連、targetRef と任意の sourceRef。
    pub(super) fn resolved_count(&self, links: &[DataLink]) -> usize {
        if self.complex || (links.is_empty() && self.other_property_owner) {
            return 0;
        }
        self.io_count
            + self.properties.values().map(Vec::len).sum::<usize>()
            + links
                .iter()
                .map(|link| 2 + usize::from(link.slot.is_some()))
                .sum::<usize>()
    }
    fn property_child(&mut self, tag: &StartTag<'_>) -> Option<()> {
        if tag.depth != 5
            || tag.name.namespace.as_deref() != Some(MODEL)
            || tag.name.local_name != "dataState"
        {
            return None;
        }
        let property = self
            .properties
            .get_mut(self.property_owner.as_ref()?)?
            .last_mut()?;
        if property.state.is_some() {
            return None;
        }
        property.state = Some(read_state(tag)?);
        self.io_count += 1;
        Some(())
    }
    fn reject_property(&mut self) {
        self.complex = true;
        // 解決済みの線は残し、不完全な項目は名称・状態の比較から外す。
        if let Some(owner) = self.property_owner.take()
            && let Some(properties) = self.properties.get_mut(&owner)
        {
            properties.pop();
        }
    }
    pub(super) fn child(&mut self, tag: &StartTag<'_>) {
        if self.property_owner.is_some() && self.property_child(tag).is_none() {
            self.reject_property();
        }
        if let Some(item) = &mut self.open {
            item.child(tag);
        }
        let Some((depth, task)) = &self.spec else {
            return;
        };
        if let Some(io) = &mut self.io {
            if io.start(tag).is_some() {
                self.io_count += 1;
            } else {
                // 不正な子だけを除いた仕様を、比較可能な完全な仕様として渡さない。
                self.io = None;
                self.complex = true;
            }
        }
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
        if self.property_owner.is_some() && !value.trim().is_empty() {
            self.reject_property();
        }
        if self.io.as_mut().is_some_and(|io| !io.text(value)) {
            self.io = None;
            self.complex = true;
        }
        if let Some(item) = &mut self.open {
            item.text(value);
        }
    }
    pub(super) fn close(&mut self, depth: usize) {
        if depth == 4 {
            self.property_owner = None;
        }
        if depth == 6
            && self
                .io
                .as_mut()
                .is_some_and(|io| io.close_child().is_none())
        {
            self.io = None;
            self.complex = true;
        }
        if let Some((_, task)) = self.spec.take_if(|(d, _)| *d == depth) {
            if let Some(spec) = self.io.take().and_then(io::Io::finish) {
                self.complex |= self.specifications.insert(task, spec).is_some();
            } else {
                self.complex = true;
            }
        }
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
                    shape_refs: edge.shape_refs(),
                    layout: edge.layout()?,
                });
            }
        }
        Ok(links)
    }
}
