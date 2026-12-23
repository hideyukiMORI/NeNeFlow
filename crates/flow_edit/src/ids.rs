use crate::EditRejection;
use alloc::format;
use flow_domain::{ElementId, NodeKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Ids {
    item: u64,
    boundary: u64,
    message: u64,
    catch: u64,
    throw: u64,
    call: u64,
    process: u64,
    global: u64,
    note: u64,
    note_line: u64,
    link: u64,
    start: u64,
    end: u64,
    task: u64,
    gateway: u64,
    pool: u64,
    sub: u64,
    lane: u64,
    flow: u64,
    object: u64,
    reference: u64,
    store: u64,
    property: u64,
    parameter: u64,
    io_set: u64,
    association: u64,
}

impl Ids {
    pub(super) fn fresh() -> Self {
        Self {
            item: 1,
            boundary: 1,
            message: 1,
            catch: 1,
            throw: 1,
            call: 1,
            process: 1,
            global: 1,
            note: 1,
            note_line: 1,
            link: 1,
            start: 1,
            end: 1,
            task: 1,
            gateway: 1,
            pool: 1,
            sub: 1,
            lane: 1,
            flow: 1,
            object: 1,
            reference: 1,
            store: 1,
            property: 1,
            parameter: 1,
            io_set: 1,
            association: 1,
        }
    }

    pub(super) fn resume(p: &flow_domain::Process) -> Self {
        let mut ids = Self::fresh();
        for id in p
            .id()
            .into_iter()
            .chain(p.document_ids())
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
                "Item" => &mut ids.item,
                "Boundary" => &mut ids.boundary,
                "Message" => &mut ids.message,
                "Catch" => &mut ids.catch,
                "Throw" => &mut ids.throw,
                "Call" => &mut ids.call,
                "Process" => &mut ids.process,
                "Global" => &mut ids.global,
                "Annotation" => &mut ids.note,
                "Association" => &mut ids.note_line,
                "Link" => &mut ids.link,
                "Task" => &mut ids.task,
                "Start" => &mut ids.start,
                "End" => &mut ids.end,
                "Gateway" => &mut ids.gateway,
                "Pool" => &mut ids.pool,
                "SubProcess" => &mut ids.sub,
                "Lane" => &mut ids.lane,
                "Flow" => &mut ids.flow,
                "DataObject" => &mut ids.object,
                "DataReference" => &mut ids.reference,
                "DataStore" => &mut ids.store,
                "IoSet" => &mut ids.io_set,
                "Property" => &mut ids.property,
                "Parameter" => &mut ids.parameter,
                "DataAssociation" => &mut ids.association,
                _ => continue,
            };
            *serial = (*serial).max(value.saturating_add(1));
        }
        ids
    }
    pub(super) fn boundary(&mut self) -> Result<ElementId, EditRejection> {
        issue("Boundary", &mut self.boundary)
    }
    pub(super) fn node(&mut self, kind: NodeKind) -> Result<ElementId, EditRejection> {
        match kind {
            NodeKind::Pool => issue("Pool", &mut self.pool),
            NodeKind::SubProcess => issue("SubProcess", &mut self.sub),
            NodeKind::Intermediate(flow_domain::IntermediateEvent::MessageCatch) => {
                issue("Catch", &mut self.catch)
            }
            NodeKind::Intermediate(flow_domain::IntermediateEvent::MessageThrow) => {
                issue("Throw", &mut self.throw)
            }
            NodeKind::CallActivity(_)
            | NodeKind::EventBased
            | NodeKind::Boundary(_)
            | NodeKind::Intermediate(_)
            | NodeKind::SignalStart
            | NodeKind::ConditionalStart
            | NodeKind::TimerStart
            | NodeKind::SignalEnd
            | NodeKind::ErrorEnd
            | NodeKind::EscalationEnd
            | NodeKind::TerminateEnd => Err(EditRejection::ReadOnly),
            NodeKind::Start | NodeKind::MessageStart => issue("Start", &mut self.start),
            NodeKind::End | NodeKind::MessageEnd => issue("End", &mut self.end),
            NodeKind::Task
            | NodeKind::UserTask
            | NodeKind::ServiceTask
            | NodeKind::ManualTask
            | NodeKind::BusinessRuleTask
            | NodeKind::ScriptTask
            | NodeKind::SendTask
            | NodeKind::ReceiveTask => issue("Task", &mut self.task),
            NodeKind::Exclusive | NodeKind::Parallel | NodeKind::Inclusive => {
                issue("Gateway", &mut self.gateway)
            }
        }
    }

    pub(super) fn item(&mut self) -> Result<ElementId, EditRejection> {
        issue("Item", &mut self.item)
    }
    pub(super) fn message(&mut self) -> Result<ElementId, EditRejection> {
        issue("Message", &mut self.message)
    }
    pub(super) fn call(&mut self) -> Result<ElementId, EditRejection> {
        issue("Call", &mut self.call)
    }
    pub(super) fn target(
        &mut self,
        kind: flow_domain::CallKind,
    ) -> Result<ElementId, EditRejection> {
        if kind == flow_domain::CallKind::Process {
            self.process = self.process.max(2);
            issue("Process", &mut self.process)
        } else {
            issue("Global", &mut self.global)
        }
    }
    pub(super) fn lane(&mut self) -> Result<ElementId, EditRejection> {
        issue("Lane", &mut self.lane)
    }

    pub(super) fn annotation(&mut self) -> Result<ElementId, EditRejection> {
        issue("Annotation", &mut self.note)
    }
    pub(super) fn note_line(&mut self) -> Result<ElementId, EditRejection> {
        issue("Association", &mut self.note_line)
    }

    pub(super) fn link_pair(&mut self) -> Result<(ElementId, ElementId, ElementId), EditRejection> {
        Ok((
            issue("Link", &mut self.link)?,
            issue("Link", &mut self.link)?,
            self.flow()?,
        ))
    }

    pub(super) fn flow(&mut self) -> Result<ElementId, EditRejection> {
        issue("Flow", &mut self.flow)
    }

    pub(super) fn reference(&mut self) -> Result<ElementId, EditRejection> {
        issue("DataReference", &mut self.reference)
    }

    pub(super) fn store(&mut self) -> Result<ElementId, EditRejection> {
        issue("DataStore", &mut self.store)
    }
    pub(super) fn property(&mut self) -> Result<ElementId, EditRejection> {
        issue("Property", &mut self.property)
    }
    pub(super) fn parameter(&mut self) -> Result<ElementId, EditRejection> {
        issue("Parameter", &mut self.parameter)
    }
    pub(super) fn for_io_change(
        &mut self,
        diagram: &flow_domain::Process,
        target: flow_domain::IoSetTarget<'_>,
        change: flow_domain::IoSetChange<'_>,
    ) -> Result<Option<ElementId>, EditRejection> {
        if matches!(change, flow_domain::IoSetChange::Parameter(_)) {
            return self.parameter().map(Some);
        }
        if diagram
            .task_io(target.task)
            .is_some_and(|spec| spec.needs_set_id(target.input, change))
        {
            return issue("IoSet", &mut self.io_set).map(Some);
        }
        Ok(None)
    }
    pub(super) fn association(&mut self) -> Result<ElementId, EditRejection> {
        issue("DataAssociation", &mut self.association)
    }
    pub(super) fn data(&mut self) -> Result<(ElementId, ElementId), EditRejection> {
        Ok((issue("DataObject", &mut self.object)?, self.reference()?))
    }
}

#[test]
fn sequence_attributes_reserve_condition_id() -> Result<(), EditRejection> {
    let key = |s| ElementId::parse(s).map_err(EditRejection::InvalidId);
    let flow = flow_domain::SequenceFlow::new(
        key("line")?,
        flow_domain::FlowSource::Node(key("from")?),
        key("to")?,
        Some(flow_domain::Expression::new("x".into(), None)),
    )
    .with_sequence_attributes(None, Some(key("Task_9")?));
    let p = flow_domain::Process::new(None, None, alloc::vec![flow]);
    assert_eq!(Ids::resume(&p).node(NodeKind::Task)?.as_str(), "Task_10");
    Ok(())
}

#[test]
fn global_calls_reserve_ids_on_resume() -> Result<(), EditRejection> {
    use flow_domain::RootDefinition;
    let task = ElementId::parse("Task_1").map_err(EditRejection::InvalidId)?;
    let user = ElementId::parse("Task_2").map_err(EditRejection::InvalidId)?;
    let p = flow_domain::Process::new(None, None, alloc::vec![]).with_roots(
        alloc::vec![RootDefinition::GlobalTask {
            id: task,
            name: None
        }],
        alloc::vec![RootDefinition::GlobalUserTask {
            id: user,
            name: None
        }],
    );
    assert_eq!(Ids::resume(&p).node(NodeKind::Task)?.as_str(), "Task_3");
    Ok(())
}

#[test]
fn error_ids_are_reserved() -> Result<(), EditRejection> {
    let id = ElementId::parse("Task_1").map_err(EditRejection::InvalidId)?;
    let p = flow_domain::Process::new(None, None, alloc::vec![]).with_roots(
        alloc::vec![flow_domain::RootDefinition::Error {
            id,
            name: None,
            code: None
        }],
        alloc::vec![],
    );
    assert_eq!(Ids::resume(&p).node(NodeKind::Task)?.as_str(), "Task_2");
    Ok(())
}

#[test]
fn signal_ids_are_reserved() -> Result<(), EditRejection> {
    let id = ElementId::parse("Task_1").map_err(EditRejection::InvalidId)?;
    let p = flow_domain::Process::new(None, None, alloc::vec![]).with_roots(
        alloc::vec![flow_domain::RootDefinition::Signal { id, name: None }],
        alloc::vec![],
    );
    assert_eq!(Ids::resume(&p).node(NodeKind::Task)?.as_str(), "Task_2");
    Ok(())
}

#[test]
fn escalation_ids_are_reserved() -> Result<(), EditRejection> {
    let id = ElementId::parse("Task_1").map_err(EditRejection::InvalidId)?;
    let p = flow_domain::Process::new(None, None, alloc::vec![]).with_roots(
        alloc::vec![],
        alloc::vec![flow_domain::RootDefinition::Escalation {
            id,
            name: None,
            code: None
        }],
    );
    assert_eq!(Ids::resume(&p).node(NodeKind::Task)?.as_str(), "Task_2");
    Ok(())
}

#[test]
fn intermediate_event_ids_are_reserved() -> Result<(), EditRejection> {
    let kind = NodeKind::Intermediate(flow_domain::IntermediateEvent::Catch);
    let mut node = flow_domain::FlowNode::new(
        ElementId::parse("e").map_err(EditRejection::InvalidId)?,
        kind,
        None,
    );
    let message = ElementId::parse("Task_2").map_err(EditRejection::InvalidId)?;
    assert!(node.define_message(
        Some(ElementId::parse("Task_1").map_err(EditRejection::InvalidId)?),
        Some(message.clone())
    ));
    let p = flow_domain::Process::new(None, None, alloc::vec![])
        .with_nodes(alloc::vec![node])
        .with_roots(
            alloc::vec![],
            alloc::vec![flow_domain::RootDefinition::Message {
                id: message,
                name: None
            }],
        );
    let mut ids = Ids::resume(&p);
    assert_eq!(ids.node(kind), Err(EditRejection::ReadOnly));
    assert_eq!(ids.node(NodeKind::Task)?.as_str(), "Task_3");
    Ok(())
}

fn issue(prefix: &str, serial: &mut u64) -> Result<ElementId, EditRejection> {
    let id = ElementId::parse(&format!("{prefix}_{serial}")).map_err(EditRejection::InvalidId)?;
    *serial = serial.checked_add(1).ok_or(EditRejection::IdExhausted)?;
    Ok(id)
}
