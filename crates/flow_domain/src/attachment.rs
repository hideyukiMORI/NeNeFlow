use crate::{Bounds, DiagramRejection as Reject, FlowNode, NodeKind};
use alloc::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attachment {
    pub activity: crate::ElementId,
    pub cancel: Option<bool>,
    pub parallel: Option<bool>,
}

impl Attachment {
    pub fn interrupts(&self) -> bool {
        self.cancel.unwrap_or(true)
    }

    pub fn parallel_multiple(&self) -> bool {
        self.parallel.unwrap_or(false)
    }
    pub fn check_hosts(nodes: &[FlowNode]) -> Result<(), Reject> {
        let owners = activities(nodes);
        for node in nodes {
            if let Some(a) = node.attachment()
                && owners.get(&a.activity).map(|n| n.parent()) != Some(node.parent())
            {
                return Err(Reject::InvalidTarget);
            }
        }
        Ok(())
    }

    fn aligned(event: &Bounds, host: &Bounds) -> bool {
        let (x, y) = event.center();
        let (cx, cy) = host.center();
        let dx = (x - cx).abs() - host.width() / 2.0;
        let dy = (y - cy).abs() - host.height() / 2.0;
        // 端数の丸めは半単位まで許容する。
        dx.max(dy).abs() <= 0.5
    }
}

fn activities(nodes: &[FlowNode]) -> BTreeMap<&crate::ElementId, &FlowNode> {
    nodes
        .iter()
        .filter(|n| n.kind().is_activity())
        .map(|n| (n.id(), n))
        .collect()
}

impl crate::Process {
    pub(crate) fn has_boundaries(&self) -> bool {
        self.nodes()
            .iter()
            .any(|n| matches!(n.kind(), NodeKind::Boundary(_)))
    }

    pub(crate) fn check_boundaries(&self) -> Result<(), Reject> {
        if !self.has_boundaries() {
            return Ok(());
        }
        if !self.lanes().is_empty() {
            return Err(Reject::InvalidLane);
        }
        let hosts = activities(self.nodes());
        for node in self.nodes() {
            if let NodeKind::Boundary(event) = node.kind() {
                let a = node.attachment().ok_or(Reject::InvalidTarget)?;
                let host = hosts.get(&a.activity).ok_or(Reject::InvalidTarget)?;
                if node.parent().is_some()
                    || host.parent().is_some()
                    || event == crate::BoundaryEvent::Unknown
                    || (event == crate::BoundaryEvent::Error && node.non_interrupting())
                    || a.parallel_multiple()
                    || !Attachment::aligned(
                        node.bounds().ok_or(Reject::MissingBounds)?,
                        host.bounds().ok_or(Reject::MissingBounds)?,
                    )
                {
                    return Err(Reject::InvalidTarget);
                }
            }
        }
        Ok(())
    }
}
