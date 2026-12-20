use crate::EditRejection;
use alloc::{format, vec::Vec};
use flow_domain::{Bounds, ElementId, FlowNode, NodeKind, Process};

#[derive(Debug, PartialEq, Eq)]
pub struct EditSession {
    process: Process,
    next_task: u64,
}

impl EditSession {
    pub fn blank() -> Result<Self, EditRejection> {
        let id = ElementId::parse("Process_1").map_err(EditRejection::InvalidId)?;
        Ok(Self {
            process: Process::new(Some(id), None, Vec::new()),
            next_task: 1,
        })
    }

    pub fn process(&self) -> &Process {
        &self.process
    }

    /// 文書座標の左上を指定する。成功時だけ採番を進めた次の版を返す。
    pub fn place_task(&self, name: &str, x: f64, y: f64) -> Result<Self, EditRejection> {
        if name.trim().is_empty() {
            return Err(EditRejection::EmptyName);
        }
        let bounds = Bounds::new(x, y, 138.0, 76.0).map_err(EditRejection::InvalidLayout)?;
        let id = ElementId::parse(&format!("Task_{}", self.next_task))
            .map_err(EditRejection::InvalidId)?;
        let node = FlowNode::new(id, NodeKind::Task, Some(name.into())).with_bounds(bounds);
        let next_task = self
            .next_task
            .checked_add(1)
            .ok_or(EditRejection::IdExhausted)?;
        let process = self
            .process
            .with_added_node(node)
            .map_err(EditRejection::DuplicateId)?;
        Ok(Self { process, next_task })
    }
}
