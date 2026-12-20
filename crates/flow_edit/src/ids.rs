use crate::EditRejection;
use alloc::format;
use flow_domain::{ElementId, NodeKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Ids {
    start: u64,
    end: u64,
    task: u64,
    gateway: u64,
    flow: u64,
}

impl Ids {
    pub(super) fn fresh() -> Self {
        Self {
            start: 1,
            end: 1,
            task: 1,
            gateway: 1,
            flow: 1,
        }
    }

    pub(super) fn node(&mut self, kind: NodeKind) -> Result<ElementId, EditRejection> {
        match kind {
            NodeKind::Start => issue("Start", &mut self.start),
            NodeKind::End => issue("End", &mut self.end),
            NodeKind::Task => issue("Task", &mut self.task),
            NodeKind::Exclusive => issue("Gateway", &mut self.gateway),
        }
    }

    pub(super) fn flow(&mut self) -> Result<ElementId, EditRejection> {
        issue("Flow", &mut self.flow)
    }
}

fn issue(prefix: &str, serial: &mut u64) -> Result<ElementId, EditRejection> {
    let id = ElementId::parse(&format!("{prefix}_{serial}")).map_err(EditRejection::InvalidId)?;
    *serial = serial.checked_add(1).ok_or(EditRejection::IdExhausted)?;
    Ok(id)
}
