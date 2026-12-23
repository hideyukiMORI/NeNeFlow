use super::{ElementId, FlowNode, Process, Reject, SequenceFlow};
use crate::{Artifact, Bounds, IntermediateEvent, NodeKind};
use alloc::sync::Arc;

impl Process {
    pub(super) fn link_editable(&self) -> bool {
        !self.is_review_only() && !self.names_only() && self.collaboration_scope().is_none()
    }

    pub fn can_link_flow(&self, id: &ElementId) -> bool {
        self.link_editable() && self.splittable_flow(id).is_ok()
    }

    fn splittable_flow(&self, id: &ElementId) -> Result<&SequenceFlow, Reject> {
        let edge = &self.flows()[self.flow_index(id)?];
        let a = self.node(edge.source())?;
        let b = self.node(edge.target())?;
        if edge.is_message()
            || a.kind().is_link()
            || b.kind().is_link()
            || a.kind() == NodeKind::EventBased
            || a.parent() != b.parent()
            || a.parent() != edge.parent()
        {
            return Err(Reject::InvalidTarget);
        }
        Ok(edge)
    }

    pub fn link_name_available(&self, owner: &ElementId, name: &str) -> bool {
        let parent = if let Ok(n) = self.node(owner) {
            n.parent()
        } else if let Ok(i) = self.flow_index(owner) {
            self.flows()[i].parent()
        } else {
            return false;
        };
        !name.trim().is_empty()
            && !self
                .nodes()
                .iter()
                .any(|n| n.parent() == parent && n.link_name() == Some(name))
    }

    pub fn linked_flow(
        &self,
        flow: &ElementId,
        name: &str,
        (send, receive, tail): (ElementId, ElementId, ElementId),
    ) -> Result<Self, Reject> {
        if !self.link_editable() || !self.link_name_available(flow, name) {
            return Err(Reject::InvalidTarget);
        }
        let edge = self.splittable_flow(flow)?;
        let (a, b) = (self.node(edge.source())?, self.node(edge.target())?);
        let first = self.placed_link(send.clone(), name, (a, b, true, flow))?;
        let next = self.with_added_node(first).map_err(Reject::DuplicateId)?;
        let second = next.placed_link(receive.clone(), name, (b, a, false, flow))?;
        let mut next = next.with_added_node(second).map_err(Reject::DuplicateId)?;
        next.direct_target(flow, &send)?;
        let next = next.with_connection(tail, &receive, b.id())?;
        next.check_edit_rules()?;
        Ok(next)
    }

    fn placed_link(
        &self,
        id: ElementId,
        name: &str,
        (near, far, send, flow): (&FlowNode, &FlowNode, bool, &ElementId),
    ) -> Result<FlowNode, Reject> {
        let event = if send {
            IntermediateEvent::Throw
        } else {
            IntermediateEvent::Catch
        };
        let kind = NodeKind::Intermediate(event);
        let base = near.bounds().ok_or(Reject::MissingBounds)?;
        let (x, y) = base.center();
        let (u, v) = far.bounds().ok_or(Reject::MissingBounds)?.center();
        let size = kind.initial_bounds(0., 0.)?;
        let mut node = FlowNode::placed(id, kind, Some(name), size.clone())?;
        if !node.define_link(None, name) {
            return Err(Reject::InvalidTarget);
        }
        let dx = (base.width() + size.width()) / 2. + 52.;
        let dy = (base.height() + size.height()) / 2. + 46.;
        let sx = if u < x || (u == x && !send) { -dx } else { dx };
        let sy = if v < y { -dy } else { dy };
        let mut fallback = None;
        for (a, b) in [
            (sx, 0.),
            (-sx, 0.),
            (0., sy),
            (0., -sy),
            (sx, sy),
            (-sx, sy),
            (sx, -sy),
            (-sx, -sy),
        ] {
            let area = size.shifted(x + a - size.width() / 2., y + b - size.height() / 2.)?;
            if self.link_space(near, &area) {
                let candidate = node.clone().with_bounds(area);
                if let Ok(placed) = self.scoped_node(candidate)
                    && placed.parent() == near.parent()
                    && self.lane_of(&placed) == self.lane_of(near)
                {
                    if self.clear_of_routes(flow, (x + a, y + b), size.width() / 2. + 4.) {
                        return Ok(placed);
                    }
                    fallback.get_or_insert(placed);
                }
            }
        }
        fallback.ok_or(Reject::AlignmentOverlap)
    }

    // 各線分の最近点が円の外にある候補を優先する。置換対象の線は消える。
    fn clear_of_routes(&self, flow: &ElementId, (x, y): (f64, f64), radius: f64) -> bool {
        self.flows()
            .iter()
            .filter(|f| f.id() != flow)
            .filter_map(SequenceFlow::layout)
            .flat_map(|edge| edge.points().windows(2))
            .all(|segment| {
                let (start, end) = (&segment[0], &segment[1]);
                let (dx, dy) = (end.x() - start.x(), end.y() - start.y());
                let (u, v) = (x - start.x(), y - start.y());
                let length = dx * dx + dy * dy;
                let t = if length > 0. {
                    ((u * dx + v * dy) / length).clamp(0., 1.)
                } else {
                    0.
                };
                let (a, b) = (u - t * dx, v - t * dy);
                a * a + b * b > radius * radius
            })
    }

    fn link_space(&self, near: &FlowNode, area: &Bounds) -> bool {
        let occupied = self
            .nodes()
            .iter()
            .filter(|n| Some(n.id()) != near.parent())
            .filter_map(FlowNode::bounds)
            .chain(self.data_shapes().filter_map(crate::DataItem::bounds))
            .chain(self.artifacts().iter().filter_map(|item| {
                if let Artifact::Annotation { bounds, .. } = item {
                    Some(bounds)
                } else {
                    None
                }
            }));
        !occupied.into_iter().any(|b| area.overlaps(b))
    }

    /// 一対一のときだけ相手を特定する。複数の送出から一つを推測しない。
    pub fn link_peer(&self, id: &ElementId) -> Option<&FlowNode> {
        let n = self.node(id).ok()?;
        let name = n.link_name()?;
        let mut peers = self.nodes().iter().filter(|p| {
            p.id() != id
                && p.link_name() == Some(name)
                && p.parent() == n.parent()
                && p.process_scope() == n.process_scope()
        });
        let peer = peers.next()?;
        (peers.next().is_none() && peer.kind().is_throwing() != n.kind().is_throwing())
            .then_some(peer)
    }

    pub fn renamed_link(&self, id: &ElementId, name: &str) -> Result<Self, Reject> {
        if !self.link_editable() {
            return Err(Reject::InvalidTarget);
        }
        let peer = self.link_peer(id).ok_or(Reject::InvalidTarget)?;
        if peer.link_name() == Some(name) {
            return Ok(self.clone());
        }
        if !self.link_name_available(id, name) {
            return Err(Reject::InvalidTarget);
        }
        let mut next = self.clone();
        for n in Arc::make_mut(&mut next.nodes)
            .iter_mut()
            .filter(|n| n.id() == id || n.id() == peer.id())
        {
            n.set_link_name(name);
        }
        next.check_edit_rules()?;
        Ok(next)
    }
}
