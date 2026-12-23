use super::*;
use flow_domain::{BoundaryChange as B, MessageTarget};

fn attach(activity: &ElementId, interrupt: bool) -> Edit<'_> {
    Edit::Boundary(B::AttachMessage {
        activity,
        interrupt,
    })
}

#[test]
fn boundary_message_moves_with_owner_and_retains_identity() -> Result<(), EditRejection> {
    let task = &id("Task_1")?;
    let event = &id("Boundary_1")?;
    let s = EditSession::blank()?.place_task("調整", 120., 140.)?;
    let a = s.apply(attach(task, true))?.apply(Edit::SetMessage {
        node: event,
        target: MessageTarget::Create("変更"),
    })?;
    let changed = a.apply(Edit::Boundary(B::SetInterrupting {
        id: event,
        interrupt: false,
    }))?;
    assert!(changed.process().nodes()[1].non_interrupting());
    assert_eq!(
        changed.process().nodes()[1].message_ref(),
        Some(&id("Message_1")?)
    );
    assert_eq!(
        changed.undo().as_ref().map(EditSession::process),
        Some(a.process())
    );
    let moved = changed.apply(Edit::Move {
        id: task,
        x: 220.,
        y: 240.,
    })?;
    moved.process().check_edit_rules()?;
    assert!(moved.apply(Edit::Remove(task)).is_err());
    assert!(
        moved
            .apply(Edit::Move {
                id: event,
                x: 20.,
                y: 20.
            })
            .is_err()
    );
    assert!(moved.apply(attach(event, true)).is_err());
    let resumed = EditSession::resume(moved.process().clone()).ok_or(EditRejection::ReadOnly)?;
    let both = resumed.apply(attach(task, true))?;
    assert_eq!(both.process().nodes()[2].id(), &id("Boundary_2")?);
    assert_ne!(
        both.process().nodes()[1].bounds(),
        both.process().nodes()[2].bounds()
    );
    let empty = moved
        .apply(Edit::Remove(event))?
        .apply(Edit::Remove(task))?;
    assert!(empty.process().nodes().is_empty());
    Ok(())
}

#[test]
fn boundary_message_protects_scope_and_directions() -> Result<(), EditRejection> {
    let task = &id("Task_1")?;
    let event = &id("Boundary_1")?;
    let pool = &id("Pool_1")?;
    let s = EditSession::blank()?.place_task("確認", 200., 180.)?;
    assert!(
        s.apply(Edit::AddLane("担当"))?
            .apply(attach(task, true))
            .is_err()
    );
    let p = s.apply(attach(task, false))?.apply(Edit::Place {
        kind: NodeKind::Pool,
        name: Some("窓口"),
        x: 50.,
        y: 400.,
    })?;
    assert!(p.apply(attach(pool, true)).is_err());
    assert!(
        p.apply(Edit::Connect {
            from: task,
            to: event
        })
        .is_err()
    );
    assert!(
        p.apply(Edit::Connect {
            from: event,
            to: pool
        })
        .is_err()
    );
    let complete = p
        .apply(Edit::Connect {
            from: pool,
            to: event,
        })?
        .apply(Edit::Connect {
            from: event,
            to: task,
        })?;
    complete.process().check_edit_rules()?;
    assert_eq!(
        complete
            .process()
            .flows()
            .iter()
            .filter(|f| f.is_message())
            .count(),
        1
    );
    Ok(())
}

#[test]
fn boundary_message_respects_subprocess_scope() -> Result<(), EditRejection> {
    let task = &id("Task_1")?;
    let nested = EditSession::blank()?
        .apply(Edit::Place {
            kind: NodeKind::SubProcess,
            name: None,
            x: 80.,
            y: 80.,
        })?
        .place_task("内部", 150., 130.)?;
    assert!(nested.apply(attach(task, false)).is_err());
    nested
        .apply(attach(&id("SubProcess_1")?, true))?
        .process()
        .check_edit_rules()?;
    Ok(())
}

#[test]
fn boundary_preview_matches_saved_pool_route() -> Result<(), EditRejection> {
    let task = &id("Task_1")?;
    let event = &id("Boundary_1")?;
    let pool = &id("Pool_1")?;
    let s = EditSession::blank()?
        .place_task("確認", 150., 200.)?
        .apply(attach(task, false))?
        .apply(Edit::Place {
            kind: NodeKind::Pool,
            name: Some("窓口"),
            x: 50.,
            y: 20.,
        })?;
    let preview = s.process().connection_layout(pool, event)?;
    assert_eq!(preview.points().len(), 4);
    let p = s.apply(Edit::Connect {
        from: pool,
        to: event,
    })?;
    assert_eq!(p.process().flows()[0].layout(), Some(&preview));
    let manual = p.apply(Edit::SetBends {
        id: &id("Flow_1")?,
        bends: &[],
    })?;
    assert_eq!(
        manual.process().flows()[0]
            .layout()
            .map(|l| l.points().len()),
        Some(2)
    );
    Ok(())
}
