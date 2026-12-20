use super::{EditSession, HISTORY_LIMIT};
use crate::{Edit, EditRejection};
use alloc::{vec, vec::Vec};
use flow_domain::{
    Bounds, EdgeLayout, FlowNode, FlowSource, NodeKind, Process, SequenceFlow, Waypoint,
};

fn chain() -> Result<EditSession, EditRejection> {
    let mut session = EditSession::blank()?;
    let mut nodes: Vec<FlowNode> = Vec::new();
    let mut flows = Vec::new();
    for index in 0..5000 {
        let x = f64::from(index) * 200.0;
        let bounds = Bounds::new(x, 0.0, 138.0, 76.0).map_err(EditRejection::InvalidLayout)?;
        let id = session.ids.node(NodeKind::Task)?;
        if let Some(previous) = nodes.last() {
            let source = FlowSource::Node(previous.id().clone());
            let start = Waypoint::new(x - 62.0, 38.0).map_err(EditRejection::InvalidLayout)?;
            let end = Waypoint::new(x, 38.0).map_err(EditRejection::InvalidLayout)?;
            let layout = EdgeLayout::new(vec![start, end]).map_err(EditRejection::InvalidLayout)?;
            flows.push(
                SequenceFlow::new(session.ids.flow()?, source, id.clone(), None)
                    .with_layout(layout),
            );
        }
        nodes.push(FlowNode::placed(
            id,
            NodeKind::Task,
            Some("申請する"),
            bounds,
        )?);
    }
    session.process = Process::new(session.process.id().cloned(), None, flows).with_nodes(nodes);
    Ok(session)
}

#[test]
fn one_snapshot() -> Result<(), EditRejection> {
    let session = chain()?;
    assert_eq!(session.process.nodes().len(), 5000);
    assert_eq!(session.process.flows().len(), 4999);
    Ok(())
}

#[test]
fn rename_shares_the_routes() -> Result<(), EditRejection> {
    let session = chain()?;
    let id = session.process.nodes()[0].id();
    let renamed = session.apply(Edit::Rename {
        id,
        name: Some("確認する"),
    })?;
    assert_eq!(renamed.process.nodes()[0].name(), Some("確認する"));
    assert_eq!(renamed.process.nodes()[0].id(), id);
    assert!(core::ptr::eq(
        session.process.flows(),
        renamed.process.flows()
    ));
    Ok(())
}

#[test]
fn bounded_history() -> Result<(), EditRejection> {
    let mut session = chain()?;
    let id = session.process.nodes()[2500].id().clone();
    for step in 1..=36 {
        session = session.apply(Edit::Move {
            id: &id,
            x: 500000.0,
            y: f64::from(step),
        })?;
    }
    assert_eq!(session.past.len(), HISTORY_LIMIT);
    while let Some(previous) = session.undo() {
        session = previous;
    }
    assert!(!session.can_undo());
    let bounds = session.process.nodes()[2500].bounds();
    assert_eq!(bounds.map(|b| b.origin().y()), Some(4.0));
    assert_eq!(session.future.len(), HISTORY_LIMIT);
    Ok(())
}
