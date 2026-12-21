use crate::EditRejection;
use alloc::format;
use flow_domain::{ElementId, NodeKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Ids {
    start: u64,
    end: u64,
    task: u64,
    gateway: u64,
    pool: u64,
    sub: u64,
    lane: u64,
    flow: u64,
}

impl Ids {
    pub(super) fn fresh() -> Self {
        Self {
            start: 1,
            end: 1,
            task: 1,
            gateway: 1,
            pool: 1,
            sub: 1,
            lane: 1,
            flow: 1,
        }
    }

    pub(super) fn resume(p: &flow_domain::Process) -> Self {
        let mut ids = Self::fresh();
        for id in p
            .id()
            .into_iter()
            .chain(p.definitions().id())
            .chain(p.styles().iter().map(|s| s.id()))
            .chain(p.lanes().iter().map(|l| l.id()))
            .chain(p.nodes().iter().map(|n| n.id()))
            .chain(p.flows().iter().map(|f| f.id()))
        {
            let Some((prefix, n)) = id.as_str().split_once('_') else {
                continue;
            };
            let Ok(value) = n.parse::<u64>() else {
                continue;
            };
            let serial = match prefix {
                "Task" => &mut ids.task,
                "Start" => &mut ids.start,
                "End" => &mut ids.end,
                "Gateway" => &mut ids.gateway,
                "Pool" => &mut ids.pool,
                "SubProcess" => &mut ids.sub,
                "Lane" => &mut ids.lane,
                "Flow" => &mut ids.flow,
                _ => continue,
            };
            *serial = (*serial).max(value.saturating_add(1));
        }
        ids
    }
    pub(super) fn node(&mut self, kind: NodeKind) -> Result<ElementId, EditRejection> {
        match kind {
            NodeKind::Pool => issue("Pool", &mut self.pool),
            NodeKind::SubProcess => issue("SubProcess", &mut self.sub),
            NodeKind::Start => issue("Start", &mut self.start),
            NodeKind::End => issue("End", &mut self.end),
            NodeKind::Task | NodeKind::UserTask | NodeKind::ServiceTask => {
                issue("Task", &mut self.task)
            }
            NodeKind::Exclusive | NodeKind::Parallel => issue("Gateway", &mut self.gateway),
        }
    }

    pub(super) fn lane(&mut self) -> Result<ElementId, EditRejection> {
        issue("Lane", &mut self.lane)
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
