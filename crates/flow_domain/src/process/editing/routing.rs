use super::{Process, Reject};
use crate::{Bounds, EdgeLayout, ElementId, FlowSource, SequenceFlow, Waypoint};
use alloc::{collections::BTreeMap, sync::Arc, vec::Vec};

fn center(bounds: &Bounds) -> Result<Waypoint, Reject> {
    let (x, y) = bounds.center();
    Ok(Waypoint::new(x, y)?)
}

type Endpoint<'a> = (&'a Bounds, bool);

fn endpoint(n: &crate::FlowNode) -> Option<Endpoint<'_>> {
    Some((n.bounds()?, n.kind() == crate::NodeKind::Pool))
}

// プールの辺は丸と矢印が角に掛からない範囲で相手に寄せる。
pub(super) fn port((bounds, pool): Endpoint<'_>, toward: &Waypoint) -> Result<Waypoint, Reject> {
    let along = |delta: f64, length: f64| {
        if !pool {
            return 0.;
        }
        let limit = (length / 2. - 12.).max(0.);
        delta.clamp(-limit, limit)
    };
    let middle = center(bounds)?;
    let dx = toward.x() - middle.x();
    let dy = toward.y() - middle.y();
    let (x, y) = if dx.abs() / bounds.width() >= dy.abs() / bounds.height() {
        (
            middle.x() + dx.signum() * bounds.width() / 2.0,
            middle.y() + along(dy, bounds.height()),
        )
    } else {
        (
            middle.x() + along(dx, bounds.width()),
            middle.y() + dy.signum() * bounds.height() / 2.0,
        )
    };
    Ok(Waypoint::new(x, y)?)
}

pub(super) fn route(
    from: Endpoint<'_>,
    to: Endpoint<'_>,
    bends: &[Waypoint],
) -> Result<EdgeLayout, Reject> {
    // 同じ図形に戻る線も、手動の中間点がなければ外側を通す。
    let loop_bends;
    let bends = if from == to && bends.is_empty() {
        let middle = center(from.0)?;
        let right = from.0.origin().x() + from.0.width() + 24.0;
        let top = from.0.origin().y() - 24.0;
        loop_bends = [
            Waypoint::new(right, middle.y())?,
            Waypoint::new(right, top)?,
            Waypoint::new(middle.x(), top)?,
        ];
        &loop_bends[..]
    } else {
        bends
    };
    let mut points = Vec::with_capacity(bends.len() + 2);
    points.push(port(from, bends.first().unwrap_or(&center(to.0)?))?);
    points.extend_from_slice(bends);
    points.push(port(to, bends.last().unwrap_or(&center(from.0)?))?);
    Ok(EdgeLayout::new(points)?)
}

#[test]
fn pool_ports_follow_the_other_end_and_leave_corner_space() -> Result<(), Reject> {
    let b = Bounds::new(0., 0., 240., 100.)?;
    for (x, y, u, v) in [
        (20., -80., 20., 0.),
        (180., 300., 180., 100.),
        (-250., 20., 0., 20.),
        (490., 75., 240., 75.),
        (1., 300., 12., 100.),
        (490., 99., 240., 88.),
    ] {
        assert_eq!(
            port((&b, true), &Waypoint::new(x, y)?)?,
            Waypoint::new(u, v)?
        );
    }
    let small = Bounds::new(0., 0., 10., 10.)?;
    assert_eq!(
        port((&small, true), &Waypoint::new(3., 110.)?)?,
        Waypoint::new(5., 10.)?
    );
    assert_eq!(
        port((&b, false), &Waypoint::new(180., 300.)?)?,
        Waypoint::new(120., 100.)?
    );
    Ok(())
}

// 反対側のプールから受けると矢印が活動の裏に隠れる。新規の線だけ外側を通す。
fn boundary_approach(
    pool: &Bounds,
    event: &Bounds,
    activity: &Bounds,
) -> Result<Option<[Waypoint; 2]>, Reject> {
    let (x, y) = event.center();
    let (cx, cy) = activity.center();
    let (px, py) = pool.center();
    let horizontal = (y - cy).abs() >= activity.height() / 2. - 0.5;
    let (along, normal, mid, origin, side, extent, depth) = if horizontal {
        (x, y, cx, cy, py, activity.width(), activity.height())
    } else {
        (y, x, cy, cx, px, activity.height(), activity.width())
    };
    let sign = (normal - origin).signum();
    if (side - origin) * sign >= -depth / 2. {
        return Ok(None);
    }
    let offset = if along >= mid { -1. } else { 1. };
    let outside = mid + offset * (extent / 2. + 32.);
    let point = |a, b| {
        if horizontal {
            Waypoint::new(a, b)
        } else {
            Waypoint::new(b, a)
        }
    };
    Ok(Some([
        point(outside, origin - sign * (depth / 2. + 20.))?,
        point(outside, normal + sign * 14.)?,
    ]))
}

#[test]
fn boundary_approach_only_bends_on_the_far_side() -> Result<(), Reject> {
    let activity = Bounds::new(100., 100., 120., 80.)?;
    for (x, y, px, py) in [
        (190., 180., 160., 20.),
        (130., 100., 160., 260.),
        (100., 140., 320., 140.),
        (220., 140., 20., 140.),
    ] {
        let event = Bounds::new(x - 18., y - 18., 36., 36.)?;
        let pool = Bounds::new(px - 10., py - 10., 20., 20.)?;
        let [a, b] = boundary_approach(&pool, &event, &activity)?.ok_or(Reject::InvalidTarget)?;
        assert!(if px == 160. {
            a.x() == b.x() && (b.x() - 160.).abs() > 60.
        } else {
            a.y() == b.y() && (b.y() - 140.).abs() > 40.
        });
        let near = Bounds::new(320. - px - 10., 280. - py - 10., 20., 20.)?;
        assert!(boundary_approach(&near, &event, &activity)?.is_none());
    }
    Ok(())
}

fn bends(flow: &SequenceFlow) -> &[Waypoint] {
    match flow.layout() {
        Some(layout) => &layout.points()[1..layout.points().len() - 1],
        None => &[],
    }
}

impl Process {
    fn shape(&self, id: &ElementId) -> Result<Endpoint<'_>, Reject> {
        endpoint(self.node(id)?).ok_or(Reject::MissingBounds)
    }

    fn check_connection(&self, from: &ElementId, to: &ElementId) -> Result<bool, Reject> {
        if self.node(from)?.parent() != self.node(to)?.parent() {
            return Err(Reject::InvalidTarget);
        }
        let a = self.node(from)?.kind();
        let b = self.node(to)?.kind();
        if a == crate::NodeKind::Pool || b == crate::NodeKind::Pool {
            return (a.message_to(b) && from != to)
                .then_some(true)
                .ok_or(Reject::InvalidTarget);
        }
        if !self.node(from)?.kind().can_start_flow() {
            return Err(Reject::InvalidSource);
        }
        if !self.node(to)?.kind().can_end_flow() {
            return Err(Reject::InvalidTarget);
        }
        Ok(false)
    }

    fn initial_route(&self, from: &ElementId, to: &ElementId) -> Result<EdgeLayout, Reject> {
        let source = self.shape(from)?;
        let target = self.shape(to)?;
        if source.1
            && let Some(a) = self.node(to)?.attachment()
        {
            let owner = self.shape(&a.activity)?.0;
            if let Some(points) = boundary_approach(source.0, target.0, owner)? {
                return route(source, target, &points);
            }
        }
        route(source, target, &[])
    }

    pub fn connection_layout(
        &self,
        from: &ElementId,
        to: &ElementId,
    ) -> Result<EdgeLayout, Reject> {
        if !self.check_connection(from, to)? {
            self.check_event_connections(Some((from, to)))?;
        }
        self.initial_route(from, to)
    }
    pub fn with_connection(
        &self,
        id: ElementId,
        from: &ElementId,
        to: &ElementId,
    ) -> Result<Self, Reject> {
        self.check_new_id(&id).map_err(Reject::DuplicateId)?;
        let message = self.check_connection(from, to)?;
        let layout = self.initial_route(from, to)?;
        let flow = SequenceFlow::new(id, FlowSource::Node(from.clone()), to.clone(), None);
        let mut next = self.clone();
        if let Some(scope) = &mut next.collaboration_scope {
            if !message || self.names_only() || self.is_review_only() {
                return Err(Reject::InvalidTarget);
            }
            Arc::make_mut(scope).add_message_flow(flow.id().clone());
        }
        let flows = next.edit_flows();
        let parent = self.node(from)?.parent();
        let at = if let Some(id) = parent {
            self.inner_flow_end(id)
        } else if message {
            flows.len()
        } else {
            flows.partition_point(|f| !f.is_message())
        };
        let route = if message { flow.as_message(None) } else { flow };
        flows.insert(at, route.with_parent(parent.cloned()).with_layout(layout));
        next.refresh_model();
        next.refresh_plane();
        next.refresh_orders()?;
        Ok(next)
    }

    pub(super) fn direct_target(&mut self, id: &ElementId, to: &ElementId) -> Result<(), Reject> {
        let index = self.flow_index(id)?;
        let from = self.flows[index].source();
        if self.check_connection(from, to)? {
            return Err(Reject::InvalidTarget);
        }
        let layout = self.initial_route(from, to)?;
        let flow = &mut self.edit_flows()[index];
        flow.set_layout(layout);
        flow.set_target(to.clone());
        Ok(())
    }

    pub fn reconnected(
        &self,
        id: &ElementId,
        from: &ElementId,
        to: &ElementId,
    ) -> Result<Self, Reject> {
        let index = self.flow_index(id)?;
        let old = &self.flows[index];
        if self.check_connection(from, to)? != old.is_message()
            || self.node(from)?.parent() != old.parent()
        {
            return Err(Reject::InvalidTarget);
        }
        if !self.node(from)?.kind().allows_condition()
            && old.condition() != crate::Condition::Absent
        {
            return Err(Reject::InvalidCondition);
        }
        let layout = route(self.shape(from)?, self.shape(to)?, bends(old))?;
        let mut next = self.clone();
        let flow = &mut next.edit_flows()[index];
        flow.set_layout(layout);
        flow.set_target(to.clone());
        if from != old.source() {
            flow.set_origin(FlowSource::Node(from.clone()));
            next.refresh_orders()?;
        } else if to != old.target() {
            next.check_event_connections(None)?;
            next.refresh_refs();
        }
        Ok(next)
    }

    pub fn bend_layout(&self, id: &ElementId, bends: &[Waypoint]) -> Result<EdgeLayout, Reject> {
        if let Some(link) = self.data_link(id) {
            return self.data_bends(link, bends);
        }
        self.layout_for(&self.flows[self.flow_index(id)?], bends)
    }
    fn layout_for(&self, flow: &SequenceFlow, bends: &[Waypoint]) -> Result<EdgeLayout, Reject> {
        route(
            self.shape(flow.source())?,
            self.shape(flow.target())?,
            bends,
        )
    }
    pub fn with_bends(&self, id: &ElementId, bends: &[Waypoint]) -> Result<Self, Reject> {
        if let Some(link) = self.data_link(id) {
            return self.replaced_link(crate::DataLink {
                layout: self.data_bends(link, bends)?,
                ..link.clone()
            });
        }
        let index = self.flow_index(id)?;
        let layout = self.layout_for(&self.flows[index], bends)?;
        let mut next = self.clone();
        next.edit_flows()[index].set_layout(layout);
        Ok(next)
    }

    pub fn moved(&self, id: &ElementId, x: f64, y: f64) -> Result<Self, Reject> {
        if let Some(b) = self.annotation(id).and_then(crate::Artifact::bounds) {
            return self.reshape_annotation(id, Bounds::new(x, y, b.width(), b.height())?);
        }
        if let Some(index) = self.data_index(id) {
            return self.moved_data(index, x, y);
        }
        let index = self
            .nodes
            .iter()
            .position(|node| node.id() == id)
            .ok_or(Reject::UnknownNode)?;
        if self.nodes[index].attachment().is_some() {
            return Err(Reject::InvalidTarget);
        }
        let old = self.nodes[index].bounds().ok_or(Reject::MissingBounds)?;
        let bounds = Bounds::new(x, y, old.width(), old.height())?;
        let mut next = self.clone();
        let dx = x - old.origin().x();
        let dy = y - old.origin().y();
        let mut offsets = BTreeMap::from([(id, dy)]);
        if self.scope_at(&self.nodes[index], &bounds)? != self.nodes[index].parent() {
            return Err(Reject::InvalidTarget);
        }
        Arc::make_mut(&mut next.nodes)[index].move_to(bounds)?;
        let carry_children = self.subplane() != Some(id);
        for (n, child) in Arc::make_mut(&mut next.nodes)
            .iter_mut()
            .zip(self.nodes())
            .filter(|(_, c)| c.attached_to(id) || (carry_children && c.parent() == Some(id)))
        {
            n.move_to(
                child
                    .bounds()
                    .ok_or(Reject::MissingBounds)?
                    .shifted(dx, dy)?,
            )?;
            offsets.insert(child.id(), dy);
        }
        next.check_boundaries()?;
        next.refresh_members();
        next.reroute(&offsets, offsets.len() > 1, dx)?;
        Ok(next)
    }

    fn move_associations(&mut self, offsets: &BTreeMap<&ElementId, f64>) -> Result<(), Reject> {
        if self.artifacts.is_empty() {
            return Ok(());
        }
        let nodes: BTreeMap<_, _> = self
            .nodes
            .iter()
            .filter_map(|n| Some((n.id(), n.bounds()?)))
            .collect();
        for item in Arc::make_mut(&mut self.artifacts) {
            if let crate::Artifact::Association { source, layout, .. } = item
                && offsets.contains_key(source)
            {
                let from = nodes.get(source).ok_or(Reject::MissingBounds)?;
                let mut points = layout.points().to_vec();
                points[0] = port((from, false), &points[1])?;
                *layout = EdgeLayout::new(points)?;
            }
        }
        Ok(())
    }

    pub(super) fn reroute(
        &mut self,
        offsets: &BTreeMap<&ElementId, f64>,
        carry: bool,
        dx: f64,
    ) -> Result<(), Reject> {
        self.move_associations(offsets)?;
        let shapes: BTreeMap<_, _> = self
            .nodes
            .iter()
            .filter_map(|node| Some((node.id(), endpoint(node)?)))
            .collect();
        for flow in Arc::make_mut(&mut self.flows) {
            let source = offsets.get(flow.source());
            let target = offsets.get(flow.target());
            if source.is_some() || target.is_some() {
                let from = shapes.get(flow.source()).ok_or(Reject::MissingBounds)?;
                let to = shapes.get(flow.target()).ok_or(Reject::MissingBounds)?;
                let shifted;
                let points = if (carry || flow.parent().is_some())
                    && source == target
                    && let Some(dy) = source
                {
                    flow.shift_label(dx, *dy)?;
                    shifted = bends(flow)
                        .iter()
                        .map(|p| Waypoint::new(p.x() + dx, p.y() + dy))
                        .collect::<Result<Vec<_>, _>>()?;
                    &shifted[..]
                } else {
                    bends(flow)
                };
                flow.set_layout(route(*from, *to, points)?);
            }
        }
        Ok(())
    }
}
