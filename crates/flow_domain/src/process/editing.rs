use super::Process;
use crate::{DiagramRejection as Reject, ElementId, FlowNode, SequenceFlow};
use alloc::{sync::Arc, vec::Vec};

mod gateways;
mod lanes;
mod routing;
mod subprocess;

impl Process {
    fn node(&self, id: &ElementId) -> Result<&FlowNode, Reject> {
        self.nodes
            .iter()
            .find(|node| node.id() == id)
            .ok_or(Reject::UnknownNode)
    }

    fn flow_index(&self, id: &ElementId) -> Result<usize, Reject> {
        self.flows
            .iter()
            .position(|flow| flow.id() == id)
            .ok_or(Reject::UnknownFlow)
    }

    fn edit_flows(&mut self) -> &mut Vec<SequenceFlow> {
        Arc::make_mut(&mut self.flows)
    }

    pub fn renamed(&self, id: &ElementId, name: Option<&str>) -> Result<Self, Reject> {
        let mut next = self.clone();
        if let Some(i) = self.lanes.iter().position(|l| l.id() == id) {
            Arc::make_mut(&mut next.lanes)[i] = crate::Lane::new(
                id.clone(),
                name.unwrap_or(""),
                self.lanes[i].bounds().clone(),
            )?
            .with_label(self.lanes[i].label().cloned());
        } else if let Some(index) = self.nodes.iter().position(|node| node.id() == id) {
            Arc::make_mut(&mut next.nodes)[index].set_name(name)?;
        } else {
            let index = self.flow_index(id)?;
            next.edit_flows()[index].set_name(name.map(Into::into));
        }
        Ok(next)
    }

    pub fn removed(&self, id: &ElementId) -> Result<Self, Reject> {
        let mut next = self.clone();
        if let Some(i) = self.lanes.iter().position(|l| l.id() == id) {
            Arc::make_mut(&mut next.lanes).remove(i);
            if next.lanes.is_empty() {
                next.lane_set = None;
                next.lane_set_name = None;
            }
        } else if self.nodes.iter().any(|node| node.id() == id) {
            Arc::make_mut(&mut next.nodes).retain(|n| n.id() != id && n.parent() != Some(id));
            next.edit_flows().retain(|flow| {
                flow.parent() != Some(id) && flow.source() != id && flow.target() != id
            });
            next.refresh_orders()?;
        } else {
            let index = self.flow_index(id)?;
            next.edit_flows().remove(index);
            next.refresh_orders()?;
        }
        next.refresh_members();
        next.prune_documentation();
        next.refresh_model();
        next.refresh_plane();
        Ok(next)
    }
}
