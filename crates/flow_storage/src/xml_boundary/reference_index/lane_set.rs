use super::{Shape, StartTag, attribute};
use alloc::sync::Arc;
use alloc::{collections::BTreeMap, string::String, vec::Vec};
use flow_domain::{ElementId, Lane, Process};

// 未対応の構造は比較・閲覧のため残し、完全に復元できた要素だけ未対応数から引く。
pub(super) struct LaneSet {
    owner: Option<Arc<ElementId>>,
    owners: BTreeMap<ElementId, Arc<ElementId>>,
    sets: usize,
    id: Option<ElementId>,
    name: Option<String>,
    entries: Vec<(ElementId, Option<String>)>,
    members: BTreeMap<ElementId, Vec<ElementId>>,
    nested: bool,
    child_set: Option<ElementId>,
    child_name: Option<String>,
    active: bool,
    reading: bool,
    text: String,
    supported: bool,
}

impl LaneSet {
    pub(super) fn new() -> Self {
        Self {
            owner: None,
            owners: BTreeMap::new(),
            sets: 0,
            id: None,
            name: None,
            entries: Vec::new(),
            members: BTreeMap::new(),
            nested: false,
            child_set: None,
            child_name: None,
            active: false,
            reading: false,
            text: String::new(),
            supported: true,
        }
    }
    pub(super) fn record(
        &mut self,
        tag: &StartTag<'_>,
        id: Option<&ElementId>,
        owner: Option<&ElementId>,
    ) {
        let lane_depth = if self.nested { 6 } else { 4 };
        match (tag.name.local_name.as_str(), tag.depth) {
            ("laneSet", 3) => self.begin_set(tag, id, owner),
            ("childLaneSet", 5)
                if self.active
                    && self.sets == 1
                    && !self.nested
                    && self.entries.len() == 1
                    && self.members.is_empty() =>
            {
                self.nested = true;
                self.child_set = id.cloned();
                self.child_name = attribute(tag.attrs, "name").map(String::from);
            }
            ("lane", depth) if self.active && depth == lane_depth => {
                let Some(key) = id else {
                    self.supported = false;
                    return;
                };
                if let Some(scope) = &self.owner {
                    self.owners.insert(key.clone(), scope.clone());
                }
                self.entries
                    .push((key.clone(), attribute(tag.attrs, "name").map(String::from)));
            }
            ("flowNodeRef", depth)
                if self.active
                    && depth == lane_depth + 1
                    && self.entries.len() > usize::from(self.nested) =>
            {
                self.reading = true;
                self.text.clear();
            }
            ("laneSet" | "childLaneSet" | "lane" | "flowNodeRef", _) => self.supported = false,
            _ => {}
        }
    }
    fn begin_set(&mut self, tag: &StartTag<'_>, id: Option<&ElementId>, owner: Option<&ElementId>) {
        if self.sets > 0 && (self.nested || self.owner.as_deref() == owner) {
            self.supported = false;
        }
        self.sets += 1;
        self.owner = owner.cloned().map(Arc::new);
        self.id = id.cloned();
        self.name = attribute(tag.attrs, "name").map(String::from);
        self.active = true;
    }
    pub(super) fn clear_scope(&mut self) {
        self.owners.clear();
    }
    pub(super) fn text(&mut self, value: &str) {
        if self.reading {
            self.text.push_str(value);
        }
    }
    pub(super) fn close(&mut self, depth: usize) {
        if depth == 3 {
            self.active = false;
        }
        if depth == (if self.nested { 7 } else { 5 }) && self.reading {
            self.reading = false;
            if let Some((lane, _)) = self.entries.last()
                && let Ok(id) = ElementId::parse(self.text.trim())
            {
                self.members.entry(lane.clone()).or_default().push(id);
            } else {
                self.supported = false;
            }
        }
    }
    pub(super) fn resolve(
        &self,
        shapes: &mut BTreeMap<ElementId, Shape>,
        labels: &mut BTreeMap<ElementId, flow_domain::Label>,
    ) -> Option<Vec<Lane>> {
        if !self.supported || self.entries.is_empty() {
            return None;
        }
        self.entries
            .iter()
            .map(|(id, name)| {
                let shape = shapes.remove(id)?;
                let b = shape.bounds?;
                match name {
                    Some(text) => Lane::new(id.clone(), text, b),
                    None => Lane::unnamed(id.clone(), b),
                }
                .ok()
                .map(|lane| {
                    lane.with_layout(shape.horizontal, self.owners.get(id).cloned())
                        .with_label(labels.remove(id))
                })
            })
            .collect()
    }
    pub(super) fn attach(
        self,
        process: &Process,
        mut lanes: Vec<Lane>,
        unsupported: &mut usize,
    ) -> Option<Process> {
        let vertical = lanes.first()?.vertical();
        if (vertical && self.nested) || (!vertical && self.sets > 1) {
            return None;
        }
        let parent = if self.nested && lanes.len() > 1 {
            Some(flow_domain::LaneParent {
                lane: lanes.remove(0),
                child_set: self.child_set,
                child_name: self.child_name,
            })
        } else if self.nested {
            return None;
        } else {
            None
        };
        let mut document = process.clone().with_lanes(lanes).ok()?;
        if let Some(parent) = parent {
            document = document.with_lane_parent(parent).ok()?;
        }
        let count = 1
            + usize::from(self.nested)
            + self.entries.len()
            + self.members.values().map(Vec::len).sum::<usize>();
        let document = document.with_lane_refs(self.members).ok()?;
        if vertical {
            return Some(document);
        }
        *unsupported -= count;
        Some(document.with_lane_set(self.id, self.name))
    }
}
