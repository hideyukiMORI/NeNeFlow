use super::{Process, Reject};
use crate::{Attachment, BoundaryEvent, Bounds, ElementId, FlowNode, NodeKind};
use alloc::sync::Arc;

const MESSAGE: NodeKind = NodeKind::Boundary(BoundaryEvent::Message);

impl Process {
    pub fn can_attach_message(&self, host: &FlowNode) -> bool {
        host.parent().is_none()
            && host.kind().is_activity()
            && !host.event_subprocess()
            && !self.vertical_lanes()
    }

    fn free_boundary_position(&self, host: &FlowNode) -> Result<Bounds, Reject> {
        let b = host.bounds().ok_or(Reject::MissingBounds)?;
        let (cx, cy) = b.center();
        let shape = MESSAGE.initial_bounds(0., 0.)?;
        let (rx, ry) = shape.center();
        let dx = b.width() / 4.;
        let dy = b.height() / 2.;
        for (x, y) in [
            (cx + dx, cy + dy),
            (cx - dx, cy - dy),
            (cx - dx, cy + dy),
            (cx + dx, cy - dy),
            (cx + 2. * dx, cy),
            (cx - 2. * dx, cy),
        ] {
            let area = shape.shifted(x - rx, y - ry)?;
            if self.boundary_fits_lane(host, &area) && !self.boundary_blocked(host.id(), &area) {
                return Ok(area);
            }
        }
        Err(Reject::AlignmentOverlap)
    }

    fn boundary_blocked(&self, host: &ElementId, area: &Bounds) -> bool {
        self.visible_nodes()
            .filter(|n| n.id() != host)
            .filter_map(FlowNode::bounds)
            .chain(self.data_shapes().filter_map(crate::DataItem::bounds))
            .chain(self.visible_artifacts().filter_map(crate::Artifact::bounds))
            .any(|b| b.overlaps(area))
    }

    pub fn attached_message(
        &self,
        activity: &ElementId,
        id: ElementId,
        interrupt: bool,
    ) -> Result<Self, Reject> {
        let host = self.node(activity)?;
        if !self.can_attach_message(host) {
            return Err(Reject::InvalidTarget);
        }
        let node = FlowNode::placed(id, MESSAGE, None, self.free_boundary_position(host)?)?
            .with_attachment(Some(Attachment {
                activity: activity.clone(),
                cancel: Some(interrupt),
                parallel: None,
            }));
        let next = self.with_added_node(node).map_err(Reject::DuplicateId)?;
        next.check_boundaries()?;
        next.check_waits(None)?;
        Ok(next)
    }

    pub fn changed_interrupt(&self, id: &ElementId, interrupt: bool) -> Result<Self, Reject> {
        let event = self.node(id)?;
        if event.kind() != MESSAGE {
            return Err(Reject::InvalidTarget);
        }
        let mut a = event.attachment().ok_or(Reject::InvalidTarget)?.clone();
        if a.interrupts() == interrupt {
            return Ok(self.clone());
        }
        a.cancel = Some(interrupt);
        let mut next = self.clone();
        let target = Arc::make_mut(&mut next.nodes)
            .iter_mut()
            .find(|n| n.id() == id)
            .ok_or(Reject::UnknownNode)?;
        *target = event.clone().with_attachment(Some(a));
        Ok(next)
    }
}
