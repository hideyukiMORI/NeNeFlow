use super::{Process, Reject, routing::route};
use crate::{DataConnection, DataLink, EdgeLayout, ElementId, Waypoint};
use alloc::vec::Vec;

impl Process {
    pub fn can_connect_data(&self, c: DataConnection<'_>) -> bool {
        self.check_data_scope().is_ok() && self.data_route(c).is_ok()
    }

    fn data_route(&self, c: DataConnection<'_>) -> Result<EdgeLayout, Reject> {
        self.check_slot(c)?;
        self.link_route(c.task, (c.data, c.input), &[])
    }

    fn check_slot(&self, c: DataConnection<'_>) -> Result<(), Reject> {
        if self.property_index(c.task, c.slot).is_some() {
            return Ok(());
        }
        let spec = self.task_io(c.task).ok_or(Reject::InvalidTarget)?;
        let slots = if c.input {
            spec.inputs()
        } else {
            spec.outputs()
        };
        slots
            .iter()
            .any(|p| &p.id == c.slot)
            .then_some(())
            .ok_or(Reject::InvalidTarget)
    }

    fn link_route(
        &self,
        task: &ElementId,
        (data, input): (&ElementId, bool),
        bends: &[Waypoint],
    ) -> Result<EdgeLayout, Reject> {
        let task = self.parameter_owner(task)?;
        let index = self.data_index(data).ok_or(Reject::InvalidTarget)?;
        self.reference_target(index)?;
        let data = self.data()[index].bounds().ok_or(Reject::MissingBounds)?;
        let covered = |b: &crate::Bounds| {
            bends.iter().any(|p| {
                (b.origin().x()..=b.origin().x() + b.width()).contains(&p.x())
                    && (b.origin().y()..=b.origin().y() + b.height()).contains(&p.y())
            })
        };
        if task.overlaps(data) || covered(task) || covered(data) {
            return Err(Reject::InvalidTarget);
        }
        let (from, to) = if input { (data, task) } else { (task, data) };
        let layout = route((from, false), (to, false), bends)?;
        if layout.points().windows(2).any(|w| w[0] == w[1])
            || layout.points().first() == layout.points().last()
        {
            return Err(Reject::InvalidTarget);
        }
        Ok(layout)
    }

    pub fn editable_link(&self, id: &ElementId) -> Result<&DataLink, Reject> {
        self.check_data_scope()?;
        let link = self.data_link(id).ok_or(Reject::UnknownFlow)?;
        self.parameter_owner(&link.task)?;
        Ok(link)
    }

    pub(super) fn data_bends(
        &self,
        link: &DataLink,
        bends: &[Waypoint],
    ) -> Result<EdgeLayout, Reject> {
        self.check_data_scope()?;
        let layout = self.link_route(&link.task, (&link.data, link.input), bends)?;
        let points = link.layout.points();
        if &points[1..points.len() - 1] == bends {
            return Ok(link.layout.clone());
        }
        Ok(layout)
    }

    pub(super) fn replaced_link(&self, link: DataLink) -> Result<Self, Reject> {
        let mut next = self.clone();
        let item = alloc::sync::Arc::make_mut(&mut next.data_links)
            .iter_mut()
            .find(|l| l.id == link.id)
            .ok_or(Reject::UnknownFlow)?;
        *item = link;
        Ok(next)
    }

    fn changed_endpoint(&self, id: &ElementId, target: &ElementId) -> Result<DataLink, Reject> {
        let mut link = self.editable_link(id)?.clone();
        if self.data_index(target).is_some() {
            let pts = link.layout.points();
            let layout =
                self.link_route(&link.task, (target, link.input), &pts[1..pts.len() - 1])?;
            if &link.data != target {
                link.data = target.clone();
                link.layout = layout;
            }
        } else {
            self.check_slot(DataConnection {
                task: &link.task,
                slot: target,
                data: &link.data,
                input: link.input,
            })?;
            link.slot = Some(target.clone());
        }
        Ok(link)
    }

    pub fn can_reconnect_data(&self, id: &ElementId, target: &ElementId) -> bool {
        self.changed_endpoint(id, target).is_ok()
    }

    pub fn reconnected_data(&self, id: &ElementId, target: &ElementId) -> Result<Self, Reject> {
        self.replaced_link(self.changed_endpoint(id, target)?)
    }

    fn association_position(&self, c: DataConnection<'_>) -> usize {
        let before: usize = self
            .model()
            .into_iter()
            .take_while(|item| item.id() != c.task)
            .map(|item| self.link_indices.get(item.id()).map_or(0, Vec::len))
            .sum();
        before
            + self
                .task_links(c.task)
                .take_while(|link| !c.input || link.input)
                .count()
    }

    pub fn connected_data(&self, id: ElementId, c: DataConnection<'_>) -> Result<Self, Reject> {
        self.check_data_scope()?;
        self.check_new_id(&id).map_err(Reject::DuplicateId)?;
        let layout = self.data_route(c)?;
        let link = DataLink {
            id,
            task: c.task.clone(),
            data: c.data.clone(),
            input: c.input,
            slot: Some(c.slot.clone()),
            shape_refs: (true, true),
            layout,
        };
        let mut links = self.data_links().to_vec();
        // BPMNPlane の重なり順をタスク内の入出力順に引きずらない。
        let order = self
            .plane()
            .map(|item| item.id().clone())
            .chain(core::iter::once(link.id.clone()))
            .collect();
        links.insert(self.association_position(c), link);
        Ok(self.clone().with_data_links(links).with_plane_order(order))
    }

    fn removable_link(&self, id: &ElementId) -> Result<usize, Reject> {
        self.check_data_scope()?;
        let index = self
            .data_links()
            .iter()
            .position(|l| &l.id == id)
            .ok_or(Reject::UnknownFlow)?;
        self.parameter_owner(&self.data_links()[index].task)?;
        // 他種のタスクの property は関連がない文書では保存対象外。
        if self.data_links().len() == 1
            && self.nodes().iter().any(|node| {
                !node.kind().supports_task_io() && !self.task_properties(node.id()).is_empty()
            })
        {
            return Err(Reject::InvalidTarget);
        }
        Ok(index)
    }

    pub fn can_remove_data_link(&self, id: &ElementId) -> bool {
        self.removable_link(id).is_ok()
    }

    pub fn removed_data_link(&self, id: &ElementId) -> Result<Self, Reject> {
        let index = self.removable_link(id)?;
        let mut links = self.data_links().to_vec();
        links.remove(index);
        Ok(self.clone().with_data_links(links))
    }
}
