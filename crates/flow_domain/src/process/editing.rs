use super::Process;
use crate::{DiagramRejection as Reject, ElementId, FlowNode, SequenceFlow};
use alloc::{sync::Arc, vec::Vec};

mod annotations;
mod associations;
mod boundary;
mod data;
mod gateways;
mod io_sets;
mod join_link;
mod lanes;
mod link_pairs;
mod links;
mod parameters;
mod pools;
mod routing;
mod subprocess;

impl Process {
    /// 工程を含む協調図、多段の工程、内部注釈や内部境界、データ関連がある図では所属と配置を固定する。
    pub fn names_only(&self) -> bool {
        !self.is_review_only()
            && (self
                .collaboration_scope()
                .is_some_and(|s| self.nodes().len() > s.processes().len())
                || self.has_nested_content()
                || !self.data_links().is_empty())
    }

    fn has_nested_content(&self) -> bool {
        self.nodes().iter().any(|n| {
            n.parent().is_some()
                && matches!(
                    n.kind(),
                    crate::NodeKind::SubProcess | crate::NodeKind::Boundary(_)
                )
        }) || self.artifacts().iter().any(|a| a.parent().is_some())
    }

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
        if let Some(index) = self.data_index(id) {
            return self.renamed_data(index, name);
        }
        let mut next = self.clone();
        if let Some(i) = self.lanes.iter().position(|l| l.id() == id) {
            Arc::make_mut(&mut next.lanes)[i] = crate::Lane::new(
                id.clone(),
                name.unwrap_or(""),
                self.lanes[i].bounds().clone(),
            )?
            .with_horizontal(self.lanes[i].explicit_horizontal())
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
        if self.annotation(id).is_some() || self.annotation_line(id).is_some() {
            return self.remove_annotation_part(id);
        }
        if let Some(index) = self.data_index(id) {
            return self.removed_data(index);
        }
        let mut next = self.clone();
        if let Some(i) = self.lanes.iter().position(|l| l.id() == id) {
            if self.lane_parent.is_some() {
                return Err(Reject::InvalidLane);
            }
            next.remove_row(i);
        } else if self.nodes.iter().any(|node| node.id() == id) {
            if self.has_task_data(id)
                || self.nodes().iter().any(|n| {
                    n.attached_to(id) || (n.parent() == Some(id) && self.has_task_data(n.id()))
                })
            {
                return Err(Reject::InvalidTarget);
            }
            if next.subplane() == Some(id) {
                next.subplane = None;
            }
            Arc::make_mut(&mut next.nodes).retain(|n| n.id() != id && n.parent() != Some(id));
            Arc::make_mut(&mut next.artifacts)
                .retain(|a| !matches!(a, crate::Artifact::Association {source,..} if source == id));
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
