use crate::{Edit, EditRejection, ids::Ids};
use alloc::{collections::VecDeque, vec::Vec};
use flow_domain::{ElementId, FlowNode, NodeKind, Process};

const HISTORY_LIMIT: usize = 32;

mod calls;
mod items;
#[cfg(test)]
mod scale;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditSession {
    process: Process,
    ids: Ids,
    past: VecDeque<Process>,
    future: Vec<Process>,
}

impl EditSession {
    pub fn blank() -> Result<Self, EditRejection> {
        let id = ElementId::parse("Process_1").map_err(EditRejection::InvalidId)?;
        Ok(Self {
            process: Process::new(Some(id), None, Vec::new()),
            ids: Ids::fresh(),
            past: VecDeque::new(),
            future: Vec::new(),
        })
    }

    /// 単一文書として検証済みの図から新しい編集履歴を開始する。
    pub fn resume(process: Process) -> Option<Self> {
        if process.is_review_only() || (process.id().is_none() && !process.pool_communication()) {
            return None;
        }
        Some(Self {
            ids: Ids::resume(&process),
            process,
            past: VecDeque::new(),
            future: Vec::new(),
        })
    }

    /// 表示用の投影は採番・変更履歴を持たず、編集状態へ昇格させない。
    pub fn inspect(process: Process) -> Self {
        Self {
            process: process.into_review_only(),
            ids: Ids::fresh(),
            past: VecDeque::new(),
            future: Vec::new(),
        }
    }

    pub fn process(&self) -> &Process {
        &self.process
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    pub fn undo(&self) -> Option<Self> {
        let mut next = self.clone();
        next.process = next.past.pop_back()?;
        next.future.push(self.process.clone());
        Some(next)
    }

    pub fn redo(&self) -> Option<Self> {
        let mut next = self.clone();
        next.process = next.future.pop()?;
        next.past.push_back(self.process.clone());
        Some(next)
    }

    pub fn place_task(&self, name: &str, x: f64, y: f64) -> Result<Self, EditRejection> {
        self.apply(Edit::Place {
            kind: NodeKind::Task,
            name: Some(name),
            x,
            y,
        })
    }

    /// 中止と差分なしは、やり直しを含めて元の履歴を保つ。
    pub fn apply(&self, edit: Edit<'_>) -> Result<Self, EditRejection> {
        if self.process.is_review_only()
            || (self.process.names_only()
                && !matches!(edit, Edit::SetBends { id, .. } if self.process.data_link(id).is_some())
                && !matches!(
                    edit,
                    Edit::Rename { .. }
                        | Edit::Cancel
                        | Edit::ConnectData(_)
                        | Edit::ReconnectData { .. }
                        | Edit::PlaceReference { .. }
                        | Edit::ChangeObject { .. }
                        | Edit::SetDataState { .. }
                        | Edit::Item(_)
                        | Edit::AddProperty { .. }
                        | Edit::AddParameter { .. }
                        | Edit::ChangeParameter { .. }
                        | Edit::ChangeIoSet(..)
                        | Edit::RemoveDataLink(_)
                ))
            || (self.process.collaboration_scope().is_some()
                && !matches!(
                    edit,
                    Edit::Place {
                        kind: NodeKind::Pool,
                        ..
                    } | Edit::Connect { .. }
                        | Edit::Rename { .. }
                        | Edit::Move { .. }
                        | Edit::SetBends { .. }
                        | Edit::Reconnect { .. }
                        | Edit::Cancel
                ))
        {
            return Err(EditRejection::ReadOnly);
        }
        let mut ids = self.ids.clone();
        let process = self.execute(edit, &mut ids)?;
        if process == self.process {
            return Ok(self.clone());
        }
        let mut past = self.past.clone();
        if past.len() == HISTORY_LIMIT {
            past.pop_front();
        }
        past.push_back(self.process.clone());
        Ok(Self {
            process,
            ids,
            past,
            future: Vec::new(),
        })
    }

    fn place_node(
        &self,
        ids: &mut Ids,
        kind: flow_domain::NodeKind,
        (name, x, y): (Option<&str>, f64, f64),
    ) -> Result<Process, EditRejection> {
        let node = FlowNode::placed(
            ids.node(kind)?,
            kind,
            name,
            kind.initial_bounds(x, y)
                .map_err(EditRejection::InvalidLayout)?,
        )?;
        if self.process.collaboration_scope().is_some() {
            return Ok(self
                .process
                .added_internal_pool(node, ids.target(flow_domain::CallKind::Process)?)?);
        }
        self.process
            .with_added_node(self.process.scoped_node(node)?)
            .map_err(EditRejection::DuplicateId)
    }
    fn annotate(
        &self,
        request: flow_domain::AnnotationEdit<'_>,
        ids: &mut Ids,
    ) -> Result<Process, EditRejection> {
        use flow_domain::AnnotationEdit as A;
        let p = &self.process;
        Ok(match request {
            A::Place { text, x, y } => p.placed_annotation(ids.annotation()?, text, (x, y))?,
            A::SetText { id, text } => p.edited_annotation(id, text)?,
            A::Resize { id, width, height } => p.resized_annotation(id, width, height)?,
            A::Associate { source, target } => p.associated(ids.note_line()?, source, target)?,
        })
    }

    fn boundary(
        &self,
        change: flow_domain::BoundaryChange<'_>,
        ids: &mut Ids,
    ) -> Result<Process, EditRejection> {
        use flow_domain::BoundaryChange as B;
        Ok(match change {
            B::AttachMessage {
                activity,
                interrupt,
            } => self
                .process
                .attached_message(activity, ids.boundary()?, interrupt)?,
            B::SetInterrupting { id, interrupt } => {
                self.process.changed_interrupt(id, interrupt)?
            }
        })
    }

    fn io_set(
        &self,
        target: flow_domain::IoSetTarget<'_>,
        change: flow_domain::IoSetChange<'_>,
        ids: &mut Ids,
    ) -> Result<Process, EditRejection> {
        let issued = ids.for_io_change(&self.process, target, change)?;
        Ok(self.process.changed_io_set(target, change, issued)?)
    }

    fn start_communication(&self, ids: &mut Ids) -> Result<Process, EditRejection> {
        Ok(self.process.started_communication(
            [ids.node(NodeKind::Pool)?, ids.node(NodeKind::Pool)?],
            ids.target(flow_domain::CallKind::Process)?,
            ids.flow()?,
        )?)
    }

    fn execute(&self, edit: Edit<'_>, ids: &mut Ids) -> Result<Process, EditRejection> {
        let diagram = &self.process;
        Ok(match edit {
            Edit::StartCommunication => self.start_communication(ids)?,
            Edit::Boundary(change) => self.boundary(change, ids)?,
            Edit::Item(change) => self.item(None, change, ids)?,
            Edit::SetMessage { node, target } => self.message(None, (node, target), ids)?,
            Edit::RemoveMessage(id) => diagram.removed_message(id)?,
            Edit::OnPage(page, edit) => self.on_page(page, *edit, ids)?,
            Edit::PlaceCall { .. } | Edit::AssignCall { .. } => self.call(None, edit, ids)?,
            Edit::Annotation(action) => self.annotate(action, ids)?,
            Edit::LinkFlow { flow, name } => diagram.linked_flow(flow, name, ids.link_pair()?)?,
            Edit::JoinLink(id) => diagram.joined_link(id)?,
            Edit::RenameLink { id, name } => diagram.renamed_link(id, name)?,
            Edit::ConnectData(connection) => {
                diagram.connected_data(ids.association()?, connection)?
            }
            Edit::ReconnectData { id, target } => diagram.reconnected_data(id, target)?,
            Edit::RemoveDataLink(id) => diagram.removed_data_link(id)?,
            Edit::ChangeIoSet(target, change) => self.io_set(target, change, ids)?,
            Edit::ChangeParameter { task, id, change } => {
                diagram.changed_parameter(task, id, change)?
            }
            Edit::AddProperty { task, name } => {
                diagram.added_property(task, ids.property()?, name)?
            }
            Edit::AddParameter { task, input, name } => {
                diagram.added_parameter(task, ids.parameter()?, (input, name))?
            }
            Edit::PlaceReference { object, name, x, y } => {
                diagram.placed_object_reference(object, ids.reference()?, (name, x, y))?
            }
            Edit::ChangeObject { id, field } => diagram.changed_object(id, field)?,
            Edit::PlaceData(data) => diagram.placed_data(ids.data()?, data)?,
            Edit::RenameStore { id, name } => diagram.renamed_store(id, name)?,
            Edit::RemoveStore(id) => diagram.removed_store(id)?,
            Edit::SetStoreAttribute { id, field } => diagram.with_store_attribute(id, field)?,
            Edit::CreateStore { id, name } => diagram.with_new_store(id, ids.store()?, name)?,
            Edit::AssignStore { id, store } => diagram.with_store_target(id, store)?,
            Edit::PlaceStore { name, x, y } => {
                diagram.placed_store(ids.reference()?, name, (x, y))?
            }
            Edit::SetDataState { id, name } => diagram.with_data_state(id, name)?,
            Edit::SetCollection { id, collection } => diagram.with_collection(id, collection)?,
            Edit::AddLane(name) => diagram.add_lane(ids.lane()?, name)?,
            Edit::ShiftLane { id, up } => diagram.shift_lane(id, up)?,
            Edit::AlignLane(id) => diagram.align_lane(id)?,
            Edit::Place { kind, name, x, y } => self.place_node(ids, kind, (name, x, y))?,
            Edit::Move { id, x, y } => diagram.moved(id, x, y)?,
            Edit::Rename { id, name } => diagram.renamed(id, name)?,
            Edit::ToggleSubProcess(id) => diagram.toggled(id)?,
            Edit::Remove(id) => diagram.removed(id)?,
            Edit::Connect { from, to } => diagram.with_connection(ids.flow()?, from, to)?,
            Edit::Reconnect { id, from, to } => diagram.reconnected(id, from, to)?,
            Edit::SetBends { id, bends } => diagram.with_bends(id, bends)?,
            Edit::SetCondition { id, expression } => diagram.with_condition(id, expression)?,
            Edit::SetDefault { gateway, flow } => diagram.with_default_flow(gateway, flow)?,
            Edit::OrderOutgoing { gateway, order } => diagram.with_outgoing(gateway, order)?,
            Edit::Cancel => diagram.clone(),
        })
    }
}
