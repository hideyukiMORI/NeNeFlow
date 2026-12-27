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
fn boundary_lane_add_in_either_order_and_move_together() -> Result<(), EditRejection> {
    let task = &id("Task_1")?;
    let edge = &id("Boundary_1")?;
    let first = &id("Lane_1")?;
    let second = &id("Lane_2")?;
    let start = EditSession::blank()?.place_task("確認", 100., 40.)?;
    let a = start
        .apply(attach(task, false))?
        .apply(Edit::AddLane("確認"))?;
    let b = start
        .apply(Edit::AddLane("確認"))?
        .apply(attach(task, false))?;
    for s in [&a, &b] {
        assert_eq!(s.process().lane_refs(first), &[task.clone(), edge.clone()]);
        s.process().check_edit_rules()?;
    }
    let both = a.apply(Edit::AddLane("審査"))?.apply(Edit::Connect {
        from: edge,
        to: task,
    })?;
    let moved = both.apply(Edit::Move {
        id: task,
        x: 110.,
        y: 250.,
    })?;
    assert!(moved.process().lane_refs(first).is_empty());
    assert_eq!(
        moved.process().lane_refs(second),
        &[task.clone(), edge.clone()]
    );
    assert_ne!(
        both.process().flows()[0].layout(),
        moved.process().flows()[0].layout()
    );
    let aligned = moved.apply(Edit::AlignLane(second))?;
    let swapped = aligned.apply(Edit::ShiftLane {
        id: second,
        up: true,
    })?;
    assert_eq!(
        swapped.process().lane_refs(second),
        moved.process().lane_refs(second)
    );
    check_boundary_removals(&swapped, second)
}

fn check_boundary_removals(swapped: &EditSession, second: &ElementId) -> Result<(), EditRejection> {
    let task = &id("Task_1")?;
    let edge = &id("Boundary_1")?;
    swapped.process().check_edit_rules()?;
    let nodes = swapped.process().nodes();
    assert_eq!(nodes[0].bounds().map(|b| b.center().1), Some(104.));
    assert_eq!(nodes[1].bounds().map(|b| b.center().1), Some(142.));
    assert!(nodes[1].non_interrupting());
    let removed = swapped.apply(Edit::Remove(second))?;
    assert_eq!(removed.process().nodes(), nodes);
    assert!(nodes.iter().all(|n| removed.process().lane_of(n).is_none()));
    let undo = removed.undo().ok_or(EditRejection::ReadOnly)?;
    assert_eq!(undo.process(), swapped.process());
    assert_eq!(undo.redo(), Some(removed));
    let without = swapped.apply(Edit::Remove(edge))?;
    assert_eq!(
        without.process().lane_refs(second),
        core::slice::from_ref(task)
    );
    assert_eq!(
        without.undo().as_ref().map(EditSession::process),
        Some(swapped.process())
    );
    Ok(())
}

#[test]
fn boundary_lane_skips_clipped_candidate_and_rejects_split() -> Result<(), EditRejection> {
    let task = &id("Task_1")?;
    let start = EditSession::blank()?.place_task("確認", 100., 120.)?;
    let clipped = start.apply(attach(task, true))?;
    assert_eq!(
        clipped.apply(Edit::AddLane("担当")),
        Err(EditRejection::Diagram(Reject::InvalidLane))
    );
    let lane = start
        .apply(Edit::AddLane("担当"))?
        .apply(attach(task, true))?;
    assert_eq!(
        lane.process().nodes()[1].bounds().map(|b| b.center().1),
        Some(120.)
    );
    for y in [10., 180., 206.] {
        assert_eq!(
            lane.apply(Edit::Move {
                id: task,
                x: 100.,
                y
            }),
            Err(EditRejection::Diagram(Reject::InvalidLane))
        );
    }
    lane.process().check_edit_rules()?;
    Ok(())
}

#[test]
fn boundary_lane_side_event_counts_toward_alignment_width() -> Result<(), EditRejection> {
    let task = &id("Task_1")?;
    let lane = &id("Lane_1")?;
    let mut s = EditSession::blank()?
        .apply(Edit::AddLane("担当"))?
        .place_task("確認", 100., 20.)?;
    for interrupt in [true, false, true, false, true] {
        s = s.apply(attach(task, interrupt))?;
    }
    let side = &s.process().nodes()[5];
    assert_eq!(side.bounds().map(|b| b.center()), Some((238., 58.)));
    let aligned = s.apply(Edit::AlignLane(lane))?;
    assert_eq!(
        aligned.process().nodes()[5].bounds().map(|b| b.center()),
        Some((238., 104.))
    );
    let blocked = s.place_task("隣の工程", 250., 120.)?;
    assert_eq!(
        blocked.apply(Edit::AlignLane(lane)),
        Err(EditRejection::Diagram(Reject::AlignmentOverlap))
    );
    assert_eq!(
        s.apply(Edit::Move {
            id: task,
            x: 720.,
            y: 20.
        }),
        Err(EditRejection::Diagram(Reject::InvalidLane))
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
