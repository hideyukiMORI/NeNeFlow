use super::*;

fn place() -> Edit<'static> {
    Edit::Place {
        kind: NodeKind::Pool,
        name: Some("配送"),
        x: 120.,
        y: 440.,
    }
}

#[test]
fn internal_pools_start_atomically() -> Result<(), EditRejection> {
    let empty = EditSession::blank()?;
    let pair = empty.apply(Edit::StartCommunication)?;
    let undo = pair.undo().ok_or(EditRejection::ReadOnly)?;
    assert_eq!(undo.process(), empty.process());
    assert_eq!(undo.redo(), Some(pair.clone()));
    let p = pair.process();
    assert!(p.pool_communication());
    assert_eq!(p.pools().count(), 2);
    assert!(p.nodes().iter().all(flow_domain::FlowNode::internal_pool));
    let first = &id("Pool_1")?;
    let second = &id("Pool_2")?;
    assert_eq!(
        p.flows()[0].layout(),
        Some(&p.connection_layout(first, second)?)
    );
    Ok(())
}

#[test]
fn internal_pools_extend_after_resume() -> Result<(), EditRejection> {
    let pair = EditSession::blank()?.apply(Edit::StartCommunication)?;
    let p = pair.process();
    let second = &id("Pool_2")?;
    let third = &id("Pool_3")?;
    let resumed = EditSession::resume(p.clone()).ok_or(EditRejection::ReadOnly)?;
    let added = resumed.apply(place())?;
    let linked = added.apply(Edit::Connect {
        from: second,
        to: third,
    })?;
    let scope = linked
        .process()
        .collaboration_scope()
        .ok_or(EditRejection::ReadOnly)?;
    assert_eq!(scope.owner(third), Some(&id("Process_3")?));
    assert_eq!(scope.owner(&id("Flow_2")?), Some(scope.id()));
    assert_eq!(
        linked.undo().as_ref().map(EditSession::process),
        Some(added.process())
    );
    let moved = linked.apply(Edit::Move {
        id: third,
        x: 220.,
        y: 470.,
    })?;
    assert!(moved.process().pool_communication());
    assert_ne!(
        linked.process().flows()[1].layout(),
        moved.process().flows()[1].layout()
    );
    Ok(())
}

#[test]
fn internal_pools_reserve_all_process_and_collaboration_ids() -> Result<(), EditRejection> {
    let blank = EditSession::blank()?;
    let a = id("Pool_1")?;
    let b = id("Pool_2")?;
    let p = blank.process().started_communication(
        [a.clone(), b.clone()],
        id("Flow_9")?,
        id("Flow_1")?,
    )?;
    for taken in ["Process_1", "Flow_9", "Collaboration_1"] {
        assert!(matches!(
            p.with_connection(id(taken)?, &a, &b),
            Err(Reject::DuplicateId(_))
        ));
    }
    let s = EditSession::resume(p).ok_or(EditRejection::ReadOnly)?;
    let added = s.apply(Edit::Connect { from: &b, to: &a })?;
    assert_eq!(added.process().flows()[1].id(), &id("Flow_10")?);
    Ok(())
}

#[test]
fn internal_pools_do_not_replace_content_or_mix_with_external_pools() -> Result<(), EditRejection> {
    let s = EditSession::blank()?;
    let external = s.apply(place())?;
    assert!(!external.process().nodes()[0].internal_pool());
    for current in [
        external,
        s.apply(Edit::AddLane("担当"))?,
        s.place_task("確認", 50., 50.)?,
    ] {
        assert!(current.apply(Edit::StartCommunication).is_err());
    }
    let pair = s.apply(Edit::StartCommunication)?;
    let first = &id("Pool_1")?;
    assert!(
        pair.apply(Edit::Connect {
            from: first,
            to: first
        })
        .is_err()
    );
    assert!(pair.apply(Edit::StartCommunication).is_err());
    assert!(pair.place_task("不可", 100., 100.).is_err());
    assert!(pair.apply(Edit::Remove(first)).is_err());
    assert!(pair.apply(Edit::AddLane("担当")).is_err());
    Ok(())
}
