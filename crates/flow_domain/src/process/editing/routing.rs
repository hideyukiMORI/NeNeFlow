use super::{Process, Reject};
use crate::{Bounds, EdgeLayout, ElementId, FlowSource, SequenceFlow, Waypoint};
use alloc::{collections::BTreeMap, sync::Arc, vec::Vec};

fn center(bounds: &Bounds) -> Result<Waypoint, Reject> {
    let (x, y) = bounds.center();
    Ok(Waypoint::new(x, y)?)
}

// 円、菱形、矩形に共通の上下左右の接点を使う。
fn port(bounds: &Bounds, toward: &Waypoint) -> Result<Waypoint, Reject> {
    let middle = center(bounds)?;
    let dx = toward.x() - middle.x();
    let dy = toward.y() - middle.y();
    let (x, y) = if dx.abs() / bounds.width() >= dy.abs() / bounds.height() {
        (middle.x() + dx.signum() * bounds.width() / 2.0, middle.y())
    } else {
        (middle.x(), middle.y() + dy.signum() * bounds.height() / 2.0)
    };
    Ok(Waypoint::new(x, y)?)
}

fn route(from: &Bounds, to: &Bounds, bends: &[Waypoint]) -> Result<EdgeLayout, Reject> {
    // 同じ図形に戻る線も、手動の中間点がなければ外側を通す。
    let loop_bends;
    let bends = if from == to && bends.is_empty() {
        let middle = center(from)?;
        let right = from.origin().x() + from.width() + 24.0;
        let top = from.origin().y() - 24.0;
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
    points.push(port(from, bends.first().unwrap_or(&center(to)?))?);
    points.extend_from_slice(bends);
    points.push(port(to, bends.last().unwrap_or(&center(from)?))?);
    Ok(EdgeLayout::new(points)?)
}

fn bends(flow: &SequenceFlow) -> &[Waypoint] {
    match flow.layout() {
        Some(layout) => &layout.points()[1..layout.points().len() - 1],
        None => &[],
    }
}

impl Process {
    fn shape(&self, id: &ElementId) -> Result<&Bounds, Reject> {
        self.node(id)?.bounds().ok_or(Reject::MissingBounds)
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

    pub fn connection_layout(
        &self,
        from: &ElementId,
        to: &ElementId,
    ) -> Result<EdgeLayout, Reject> {
        if !self.check_connection(from, to)? {
            self.check_event_connections(Some((from, to)))?;
        }
        route(self.shape(from)?, self.shape(to)?, &[])
    }
    pub fn with_connection(
        &self,
        id: ElementId,
        from: &ElementId,
        to: &ElementId,
    ) -> Result<Self, Reject> {
        self.check_new_id(&id).map_err(Reject::DuplicateId)?;
        let message = self.check_connection(from, to)?;
        let layout = route(self.shape(from)?, self.shape(to)?, &[])?;
        let flow = SequenceFlow::new(id, FlowSource::Node(from.clone()), to.clone(), None);
        let mut next = self.clone();
        let flows = next.edit_flows();
        let parent = self.node(from)?.parent();
        let at = if let Some(id) = parent {
            self.inner_flow_end(id)
        } else if message {
            flows.len()
        } else {
            flows.partition_point(|f| !f.is_message())
        };
        let route = if message { flow.as_message() } else { flow };
        flows.insert(at, route.with_parent(parent.cloned()).with_layout(layout));
        next.refresh_model();
        next.refresh_plane();
        next.refresh_orders()?;
        Ok(next)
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
        let index = self.flow_index(id)?;
        let layout = self.layout_for(&self.flows[index], bends)?;
        let mut next = self.clone();
        next.edit_flows()[index].set_layout(layout);
        Ok(next)
    }

    pub fn moved(&self, id: &ElementId, x: f64, y: f64) -> Result<Self, Reject> {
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
                points[0] = port(from, &points[1])?;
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
            .filter_map(|node| node.bounds().map(|bounds| (node.id(), bounds)))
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
                flow.set_layout(route(from, to, points)?);
            }
        }
        Ok(())
    }
}
