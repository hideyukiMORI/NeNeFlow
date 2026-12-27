use super::{Process, Reject};
use crate::{Bounds, ElementId, FlowNode, Lane};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
    vec::Vec,
};

fn check_rows(lanes: &[Lane]) -> Result<(), Reject> {
    for pair in lanes.windows(2) {
        if pair[0].vertical() != pair[1].vertical()
            || (pair[0].process_scope() == pair[1].process_scope() && !pair[0].precedes(&pair[1]))
        {
            return Err(Reject::InvalidLane);
        }
    }
    Ok(())
}

impl Process {
    pub fn lane_parent(&self) -> Option<&crate::LaneParent> {
        self.lane_parent.as_deref()
    }

    pub fn with_lane_parent(mut self, parent: crate::LaneParent) -> Result<Self, Reject> {
        if !parent.encloses(self.lanes()) {
            return Err(Reject::InvalidLane);
        }
        self.check_new_id(parent.lane.id())
            .map_err(Reject::DuplicateId)?;
        if let Some(key) = &parent.child_set {
            self.check_new_id(key).map_err(Reject::DuplicateId)?;
        }
        self.lane_parent = Some(Arc::new(parent));
        self.refresh_plane();
        Ok(self)
    }
    pub fn lane_scope(&self) -> Option<&ElementId> {
        let scope = self.lanes.first()?.process_scope()?;
        (self.lanes.last()?.process_scope() == Some(scope)).then_some(scope)
    }
    pub fn vertical_lanes(&self) -> bool {
        self.lanes.first().is_some_and(Lane::vertical)
    }
    pub fn lane_set_id(&self) -> Option<&ElementId> {
        self.lane_set.as_ref()
    }
    pub fn lane_set_name(&self) -> Option<&str> {
        self.lane_set_name.as_deref()
    }
    pub fn with_lane_set(
        mut self,
        id: Option<ElementId>,
        name: Option<alloc::string::String>,
    ) -> Self {
        if self.lanes.is_empty() {
            self.declarations.insert(crate::Declaration::EmptyLaneSet);
        }
        self.lane_set = id;
        self.lane_set_name = name;
        self
    }
    pub fn lanes(&self) -> &[Lane] {
        &self.lanes
    }
    /// 宣言順の各位置がどの行を指すかを保持し、上下入替では行の中身を交換する。
    pub fn declared_lanes(&self) -> impl Iterator<Item = &Lane> {
        self.lane_order.iter().map(|&row| &self.lanes[row])
    }

    pub(super) fn remove_row(&mut self, row: usize) {
        Arc::make_mut(&mut self.lanes).remove(row);
        Arc::make_mut(&mut self.lane_order).retain_mut(|i| {
            if *i == row {
                return false;
            }
            if *i > row {
                *i -= 1;
            }
            true
        });
        if self.lanes.is_empty() {
            self.lane_set = None;
            self.lane_set_name = None;
        }
    }

    pub fn lane_of(&self, node: &FlowNode) -> Option<&Lane> {
        self.checked_lane(node).ok().flatten()
    }

    fn checked_lane(&self, node: &FlowNode) -> Result<Option<&Lane>, Reject> {
        if node.parent().is_some() || node.kind() == crate::NodeKind::Pool {
            return Ok(None);
        }
        let Some(b) = node.bounds() else {
            return Ok(None);
        };
        self.lane_at(b, node.process_scope())
    }

    fn lane_at(&self, b: &Bounds, scope: Option<&ElementId>) -> Result<Option<&Lane>, Reject> {
        let center = if self.vertical_lanes() {
            b.origin().x() + b.width() / 2.
        } else {
            b.origin().y() + b.height() / 2.
        };
        let end = self.lanes.partition_point(|l| {
            l.process_scope() < scope || (l.process_scope() == scope && l.start() <= center)
        });
        let mut matches = self.lanes[..end]
            .iter()
            .rev()
            .take(2)
            .filter(|l| l.process_scope() == scope && l.contains(b));
        let first = matches.next();
        if matches.next().is_some() {
            return Err(Reject::InvalidLane);
        }
        Ok(first)
    }

    pub(crate) fn boundary_fits_lane(&self, host: &FlowNode, area: &Bounds) -> bool {
        if self.lanes.is_empty() {
            return true;
        }
        if host.parent().is_some() {
            return false;
        }
        match self.checked_lane(host) {
            Ok(Some(lane)) => {
                let row = lane.bounds();
                area.origin().x() >= row.origin().x()
                    && area.origin().y() >= row.origin().y()
                    && area.origin().x() + area.width() <= row.origin().x() + row.width()
                    && area.origin().y() + area.height() <= row.origin().y() + row.height()
            }
            Ok(None) => matches!(self.lane_at(area, host.process_scope()), Ok(None)),
            Err(_) => false,
        }
    }

    pub fn with_lanes(mut self, lanes: Vec<Lane>) -> Result<Self, Reject> {
        let mut seen: BTreeSet<_> = self
            .id()
            .into_iter()
            .chain(self.document_ids())
            .chain(self.nodes.iter().map(|n| n.id()))
            .chain(self.flows.iter().map(|f| f.id()))
            .collect();
        for lane in &lanes {
            if !seen.insert(lane.id()) {
                return Err(Reject::DuplicateId(crate::DuplicateId));
            }
        }
        let mut indexed: Vec<_> = lanes.into_iter().enumerate().collect();
        indexed.sort_unstable_by(|(_, a), (_, b)| {
            a.process_scope()
                .cmp(&b.process_scope())
                .then_with(|| a.start().total_cmp(&b.start()))
        });
        let mut order = alloc::vec![0; indexed.len()];
        let lanes: Vec<_> = indexed
            .into_iter()
            .enumerate()
            .map(|(row, (slot, lane))| {
                order[slot] = row;
                lane
            })
            .collect();
        check_rows(&lanes)?;
        if self.lane_parent().is_some_and(|p| !p.encloses(&lanes)) {
            return Err(Reject::InvalidLane);
        }
        self.lane_order = Arc::new(order);
        self.declarations.remove(&crate::Declaration::EmptyLaneSet);
        if lanes.is_empty() {
            self.lane_set = None;
            self.lane_set_name = None;
        }
        self.lanes = Arc::new(lanes);
        if self.lanes.iter().any(Lane::review_child) {
            for node in self.nodes() {
                self.checked_lane(node)?;
            }
        }
        self.refresh_members();
        self.refresh_plane();
        Ok(self)
    }

    pub(super) fn vertical_pool(&self) -> bool {
        self.participant()
            .is_some_and(|p| p.horizontal == Some(false))
    }
    pub fn can_add_lane(&self) -> bool {
        self.lane_parent.is_none() && !self.vertical_pool()
    }
    pub fn add_lane(&self, id: ElementId, name: &str) -> Result<Self, Reject> {
        if !self.can_add_lane() {
            return Err(Reject::InvalidLane);
        }
        self.check_new_id(&id).map_err(Reject::DuplicateId)?;
        let area = match self.lanes.last().map(Lane::bounds) {
            Some(b) => Bounds::new(
                b.origin().x(),
                b.origin().y() + b.height(),
                b.width(),
                b.height(),
            )?,
            None => Bounds::new(-96., 0., 960., 208.)?,
        };
        let mut next = self.clone();
        next.declarations.remove(&crate::Declaration::EmptyLaneSet);
        Arc::make_mut(&mut next.lanes).push(Lane::new(id, name, area)?);
        Arc::make_mut(&mut next.lane_order).push(self.lanes.len());
        next.check_boundaries()?;
        next.refresh_members();
        next.refresh_plane();
        Ok(next)
    }

    pub fn shift_lane(&self, id: &ElementId, up: bool) -> Result<Self, Reject> {
        let i = self
            .lanes
            .iter()
            .position(|l| l.id() == id)
            .ok_or(Reject::InvalidLane)?;
        let j = if up {
            i.checked_sub(1).ok_or(Reject::InvalidLane)?
        } else {
            i + 1
        };
        let top = i.min(j);
        let bottom = i.max(j);
        let a = &self.lanes[top];
        let b = self.lanes.get(bottom).ok_or(Reject::InvalidLane)?;
        let y = a.bounds().origin().y();
        let z = b.bounds().origin().y();
        let lower = z + (b.bounds().height() - a.bounds().height());
        let mut next = self.clone();
        let lanes = Arc::make_mut(&mut next.lanes);
        lanes[top] = b.at_y(y)?;
        lanes[bottom] = a.at_y(lower)?;
        check_rows(lanes)?;
        let mut offsets = BTreeMap::new();
        for node in self.nodes.iter() {
            match self.lane_of(node) {
                Some(l) if l.id() == a.id() => {
                    offsets.insert(node.id(), lower - y);
                }
                Some(l) if l.id() == b.id() => {
                    offsets.insert(node.id(), y - z);
                }
                Some(_) | None => {}
            }
        }
        next.translate(self, &offsets, true)?;
        next.refresh_plane();
        Ok(next)
    }

    pub fn align_lane(&self, id: &ElementId) -> Result<Self, Reject> {
        let lane = self
            .lanes
            .iter()
            .find(|l| l.id() == id)
            .ok_or(Reject::InvalidLane)?;
        let area = lane.bounds();
        let mut offsets = BTreeMap::new();
        let mut groups = BTreeMap::new();
        for node in self.nodes.iter() {
            let Some(b) = node.bounds().filter(|_| self.lane_of(node) == Some(lane)) else {
                continue;
            };
            let owner = node.attachment().map_or(node.id(), |a| &a.activity);
            let left = b.origin().x();
            let right = left + b.width();
            let span = groups.entry(owner).or_insert((left, right));
            span.0 = span.0.min(left);
            span.1 = span.1.max(right);
            if node.attachment().is_some() {
                continue;
            }
            let y = area.origin().y() + (area.height() - b.height()) / 2.;
            if y != b.origin().y() {
                offsets.insert(node.id(), y - b.origin().y());
            }
        }
        let mut spans: Vec<_> = groups.into_values().collect();
        spans.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        if spans.windows(2).any(|p| p[0].1 > p[1].0) {
            return Err(Reject::AlignmentOverlap);
        }
        let mut next = self.clone();
        next.translate(self, &offsets, false)?;
        Ok(next)
    }

    fn translate(
        &mut self,
        before: &Self,
        offsets: &BTreeMap<&ElementId, f64>,
        carry: bool,
    ) -> Result<(), Reject> {
        if offsets.is_empty() && !carry {
            return Ok(());
        }
        let mut offsets = offsets.clone();
        for n in before.nodes() {
            let owner = n
                .attachment()
                .map(|a| &a.activity)
                .or_else(|| n.parent().filter(|id| Some(*id) != before.subplane()));
            if let Some(dy) = owner.and_then(|id| offsets.get(id)).copied() {
                offsets.insert(n.id(), dy);
            }
        }
        for (node, old) in Arc::make_mut(&mut self.nodes)
            .iter_mut()
            .zip(before.nodes.iter())
        {
            if let Some(dy) = offsets.get(node.id()) {
                let b = old.bounds().ok_or(Reject::MissingBounds)?;
                node.move_to(Bounds::new(
                    b.origin().x(),
                    b.origin().y() + dy,
                    b.width(),
                    b.height(),
                )?)?;
            }
        }
        if self
            .nodes
            .iter()
            .zip(before.nodes.iter())
            .any(|(n, o)| self.lane_of(n).map(Lane::id) != before.lane_of(o).map(Lane::id))
        {
            return Err(Reject::InvalidLane);
        }
        self.check_boundaries()?;
        self.reroute(&offsets, carry, 0.)
    }
}
