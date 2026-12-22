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
    parent: Option<usize>,
    inside_child_set: bool,
    children: usize,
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
            parent: None,
            inside_child_set: false,
            children: 0,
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
        let lane_depth = if self.inside_child_set { 6 } else { 4 };
        match (tag.name.local_name.as_str(), tag.depth) {
            ("laneSet", 3) => self.begin_set(tag, id, owner),
            ("childLaneSet", 5)
                if self.active
                    && self.sets == 1
                    && self.parent.is_none()
                    && !self.entries.is_empty() =>
            {
                self.parent = self.entries.len().checked_sub(1);
                self.inside_child_set = true;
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
                self.children += usize::from(self.inside_child_set);
                self.entries
                    .push((key.clone(), attribute(tag.attrs, "name").map(String::from)));
            }
            ("flowNodeRef", depth)
                if self.active && depth == lane_depth + 1 && !self.entries.is_empty() =>
            {
                self.reading = true;
                self.text.clear();
            }
            ("laneSet" | "childLaneSet" | "lane" | "flowNodeRef", _) => self.supported = false,
            _ => {}
        }
    }
    fn begin_set(&mut self, tag: &StartTag<'_>, id: Option<&ElementId>, owner: Option<&ElementId>) {
        if self.sets > 0 && (self.parent.is_some() || self.owner.as_deref() == owner) {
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
        if depth == 5 {
            self.inside_child_set = false;
        }
        if depth == 3 {
            self.active = false;
        }
        if depth == (if self.inside_child_set { 7 } else { 5 }) && self.reading {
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
        if !self.supported || self.sets == 0 {
            return None;
        }
        self.entries
            .iter()
            .enumerate()
            .map(|(i, (id, name))| {
                let shape = shapes.remove(id)?;
                let b = shape.bounds?;
                match name {
                    Some(text) => Lane::new(id.clone(), text, b),
                    None => Lane::unnamed(id.clone(), b),
                }
                .ok()
                .map(|lane| {
                    lane.with_layout(shape.horizontal, self.owners.get(id).cloned())
                        .with_review_child(
                            (shape.horizontal == Some(false)
                                || self.entries.len() > self.children + 1)
                                && self.parent.is_some_and(|parent| {
                                    i > parent && i <= parent + self.children
                                }),
                        )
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
        if lanes.is_empty()
            && self.sets == 1
            && process.id().is_some()
            && self.owner.as_deref() == process.id()
        {
            *unsupported -= 1;
            return Some(process.clone().with_lane_set(self.id, self.name));
        }
        let vertical = lanes.first()?.vertical();
        if !vertical && self.sets > 1 {
            return None;
        }
        let mixed = self.parent.is_some() && lanes.len() > self.children + 1;
        let parent = if let Some(index) = self.parent {
            let lane = lanes.remove(index);
            if self.children == 0
                || vertical != lane.vertical()
                || (!vertical && !mixed && self.members.contains_key(lane.id()))
            {
                return None;
            }
            Some(flow_domain::LaneParent {
                lane,
                child_set: self.child_set,
                child_name: self.child_name,
            })
        } else {
            None
        };
        let mut document = process.clone().with_lanes(lanes).ok()?;
        if let Some(parent) = parent {
            document = document.with_lane_parent(parent).ok()?;
        }
        let count = 1
            + usize::from(self.parent.is_some())
            + self.entries.len()
            + self.members.values().map(Vec::len).sum::<usize>();
        let document = document.with_lane_refs(self.members).ok()?;
        if vertical || mixed {
            return Some(document);
        }
        *unsupported -= count;
        Some(document.with_lane_set(self.id, self.name))
    }
}
