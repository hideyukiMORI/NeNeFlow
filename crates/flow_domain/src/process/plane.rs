use super::Process;
use crate::{ElementId, PlaneItem};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
    vec::Vec,
};

impl Process {
    fn natural_plane(&self) -> impl Iterator<Item = PlaneItem<'_>> {
        self.lane_parent()
            .into_iter()
            .map(|parent| &parent.lane)
            .chain(self.lanes())
            .map(PlaneItem::Lane)
            .chain(self.nodes().iter().map(PlaneItem::Node))
            .chain(self.flows().iter().map(PlaneItem::Edge))
            .chain(self.data_shapes().map(PlaneItem::Data))
            .chain(self.data_links().iter().map(PlaneItem::DataLink))
            .chain(self.artifacts().iter().map(PlaneItem::Artifact))
    }

    /// 図の重なり順だけを復元し、コネクタの意味上の順序は変更しない。
    pub fn plane(&self) -> impl Iterator<Item = PlaneItem<'_>> {
        let sorted = self.plane_order.as_ref().map(|order| {
            let mut items: BTreeMap<_, _> =
                self.natural_plane().map(|item| (item.id(), item)).collect();
            order
                .iter()
                .filter_map(|id| items.remove(id))
                .collect::<Vec<_>>()
        });
        self.natural_plane()
            .take(if sorted.is_some() { 0 } else { usize::MAX })
            .chain(sorted.into_iter().flatten())
    }

    pub fn subplane(&self) -> Option<&ElementId> {
        self.subplane.as_ref()
    }

    pub fn with_subplane(mut self, owner: Option<ElementId>) -> Self {
        if self.subplane == owner {
            return self;
        }
        self.subplane = owner;
        self.refresh_plane();
        self
    }

    pub fn with_plane_order(mut self, order: Vec<ElementId>) -> Self {
        self.plane_order = Some(Arc::new(order));
        self.refresh_plane();
        self
    }

    pub(super) fn refresh_plane(&mut self) {
        let order = self.plane_order.take();
        if order.is_none() && self.subplane.is_none() {
            return;
        }
        let order = order.as_deref().map_or(&[][..], Vec::as_slice);
        if self.subplane.is_none() && self.natural_plane().map(|e| e.id()).eq(order.iter()) {
            return;
        }
        let mut live: BTreeSet<_> = self.natural_plane().map(|e| e.id()).collect();
        let mut sequence: Vec<_> = order
            .iter()
            .filter(|id| live.remove(*id))
            .cloned()
            .collect();
        sequence.extend(
            self.natural_plane()
                .filter(|e| live.contains(e.id()))
                .map(|e| e.id().clone()),
        );
        if let Some(owner) = self.subplane() {
            let children: BTreeSet<_> = self
                .natural_plane()
                .filter(|e| e.on_subplane(owner))
                .map(|e| e.id())
                .collect();
            sequence.sort_by_key(|id| children.contains(id));
        }
        if !self.natural_plane().map(|e| e.id()).eq(sequence.iter()) {
            self.plane_order = Some(Arc::new(sequence));
        }
    }
}
