use super::{Shape, StartTag, attribute};
use alloc::{collections::BTreeMap, string::String, vec::Vec};
use flow_domain::{ElementId, Lane, Process};

// 未対応の構造は比較・閲覧のため残し、完全に復元できた要素だけ未対応数から引く。
pub(super) struct LaneSet {
    id: Option<ElementId>,
    name: Option<String>,
    entries: Vec<(ElementId, Option<String>)>,
    members: BTreeMap<ElementId, Vec<ElementId>>,
    active: bool,
    reading: bool,
    text: String,
    supported: bool,
    seen: bool,
}

impl LaneSet {
    pub(super) fn new() -> Self {
        Self {
            id: None,
            name: None,
            entries: Vec::new(),
            members: BTreeMap::new(),
            active: false,
            reading: false,
            text: String::new(),
            supported: true,
            seen: false,
        }
    }
    pub(super) fn record(&mut self, tag: &StartTag<'_>, id: Option<&ElementId>) {
        match (tag.name.local_name.as_str(), tag.depth) {
            ("laneSet", 3) if !self.seen => {
                self.id = id.cloned();
                self.name = attribute(tag.attrs, "name").map(String::from);
                self.active = true;
                self.seen = true;
            }
            ("lane", 4) if self.active => {
                if let Some(key) = id {
                    self.entries
                        .push((key.clone(), attribute(tag.attrs, "name").map(String::from)));
                } else {
                    self.supported = false;
                }
            }
            ("flowNodeRef", 5) if self.active && !self.entries.is_empty() => {
                self.reading = true;
                self.text.clear();
            }
            ("laneSet" | "lane" | "flowNodeRef", _) => self.supported = false,
            _ => {}
        }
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
        if depth == 5 && self.reading {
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
                    lane.with_horizontal(shape.explicit_horizontal)
                        .with_label(labels.remove(id))
                })
            })
            .collect()
    }
    pub(super) fn attach(
        self,
        process: &Process,
        lanes: Vec<Lane>,
        unsupported: &mut usize,
    ) -> Option<Process> {
        let document = process.clone().with_lanes(lanes).ok()?;
        let count = 1 + self.entries.len() + self.members.values().map(Vec::len).sum::<usize>();
        let document = document.with_lane_refs(self.members).ok()?;
        *unsupported -= count;
        Some(document.with_lane_set(self.id, self.name))
    }
}
