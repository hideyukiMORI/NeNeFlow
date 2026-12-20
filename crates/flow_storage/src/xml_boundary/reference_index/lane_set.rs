use super::{Shape, StartTag, attribute};
use alloc::{collections::BTreeMap, string::String, vec::Vec};
use flow_domain::{ElementId, Lane, Process};

// 未対応の構造は比較・閲覧のため残し、完全に復元できた要素だけ未対応数から引く。
pub(super) struct LaneSet {
    entries: Vec<(ElementId, String)>,
    owners: BTreeMap<ElementId, usize>,
    active: bool,
    reading: bool,
    text: String,
    supported: bool,
    seen: bool,
}

impl LaneSet {
    pub(super) fn new() -> Self {
        Self {
            entries: Vec::new(),
            owners: BTreeMap::new(),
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
                self.active = true;
                self.seen = true;
            }
            ("lane", 4) if self.active => {
                if let (Some(key), Some(name)) = (id, attribute(tag.attrs, "name")) {
                    self.entries.push((key.clone(), name.into()));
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
            if let Ok(id) = ElementId::parse(self.text.trim()) {
                if self.owners.insert(id, self.entries.len() - 1).is_some() {
                    self.supported = false;
                }
            } else {
                self.supported = false;
            }
        }
    }
    pub(super) fn resolve(&self, shapes: &mut BTreeMap<ElementId, Shape>) -> Option<Vec<Lane>> {
        if !self.supported || self.entries.is_empty() {
            return None;
        }
        self.entries
            .iter()
            .map(|(id, name)| {
                let b = shapes.remove(id)?.bounds?;
                Lane::new(id.clone(), name, b).ok()
            })
            .collect()
    }
    pub(super) fn attach(
        mut self,
        process: &Process,
        lanes: Vec<Lane>,
        unsupported: &mut usize,
    ) -> Option<Process> {
        let document = process.clone().with_lanes(lanes).ok()?;
        let count = 1 + self.entries.len() + self.owners.len();
        for n in document.nodes() {
            let declared = self.owners.remove(n.id()).map(|i| &self.entries[i].0);
            if document.lane_of(n).map(Lane::id) != declared {
                return None;
            }
        }
        if !self.owners.is_empty() {
            return None;
        }
        *unsupported -= count;
        Some(document)
    }
}
