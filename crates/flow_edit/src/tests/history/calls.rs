use super::*;
use alloc::boxed::Box;
use flow_domain::{CallKind as Kind, CallTarget as Target};

fn place(target: Target<'_>) -> Edit<'_> {
    Edit::PlaceCall {
        target,
        x: 40.,
        y: 60.,
    }
}

#[test]
fn call_creation_is_atomic_and_reassignment_keeps_the_flow() -> Result<(), EditRejection> {
    let initial = EditSession::blank()?.place_task("記録", 300., 60.)?;
    let created = initial.apply(place(Target::Create(Kind::Process, "準備")))?;
    assert_eq!(
        created.undo().as_ref().map(EditSession::process),
        Some(initial.process())
    );
    let call = &id("Call_1")?;
    let connected = created.apply(Edit::Connect {
        from: call,
        to: &id("Task_1")?,
    })?;
    let changed = connected.apply(Edit::AssignCall {
        id: call,
        target: Target::Create(Kind::UserTask, "点検"),
    })?;
    let node = &changed.process().nodes()[1];
    assert_eq!(node.kind(), NodeKind::CallActivity(Kind::UserTask));
    assert_eq!(node.id(), call);
    assert_eq!(node.name(), Some("準備"));
    assert_eq!(node.bounds(), connected.process().nodes()[1].bounds());
    assert_eq!(changed.process().flows(), connected.process().flows());
    assert_eq!(changed.process().diagrams().count(), 2);
    let restored = changed.undo().ok_or(Reject::UnknownNode)?;
    assert_eq!(restored.process(), connected.process());
    Ok(())
}

#[test]
fn call_pages_share_history_ids_and_targets() -> Result<(), EditRejection> {
    let created = EditSession::blank()?
        .apply(place(Target::Create(Kind::Process, "準備")))?
        .place_task("記録", 300., 60.)?;
    let page = &id("Process_2")?;
    let inserted = created.apply(Edit::OnPage(
        page,
        Box::new(Edit::Place {
            kind: NodeKind::Task,
            name: Some("観測"),
            x: 300.,
            y: 60.,
        }),
    ))?;
    let both = inserted.apply(Edit::OnPage(
        page,
        Box::new(place(Target::Create(Kind::Task, "確認"))),
    ))?;
    let child = both
        .process()
        .diagrams()
        .nth(1)
        .ok_or(Reject::UnknownNode)?;
    assert_eq!(child.nodes()[0].id(), &id("Task_2")?);
    assert_eq!(child.nodes()[1].called_element(), Some(&id("Global_1")?));
    let undone = both.undo().ok_or(Reject::UnknownNode)?;
    assert_eq!(undone.process(), inserted.process());
    assert_eq!(
        undone.redo().as_ref().map(EditSession::process),
        Some(both.process())
    );
    let resumed = EditSession::resume(both.process().clone()).ok_or(Reject::UnknownNode)?;
    let changed = resumed.apply(Edit::AssignCall {
        id: &id("Call_1")?,
        target: Target::Existing(&id("Global_1")?),
    })?;
    assert_eq!(
        changed.process().nodes()[0].kind(),
        NodeKind::CallActivity(Kind::Task)
    );
    let removed = changed.apply(Edit::Remove(&id("Call_1")?))?;
    assert_eq!(removed.process().diagrams().count(), 2);
    assert_eq!(removed.process().call_targets().count(), 3);
    Ok(())
}

#[test]
fn call_invalid_targets_and_page_changes_are_rejected() -> Result<(), EditRejection> {
    let created = EditSession::blank()?.apply(place(Target::Create(Kind::Process, "準備")))?;
    let child = &id("Process_2")?;
    for target in [
        Target::Existing(&id("Missing")?),
        Target::Existing(&id("Process_1")?),
        Target::Existing(&id("Call_1")?),
        Target::Create(Kind::Unspecified, "名称"),
        Target::Create(Kind::Task, " "),
    ] {
        assert!(created.apply(place(target)).is_err());
    }
    for edit in [
        place(Target::Existing(child)),
        Edit::Remove(&id("Call_1")?),
        Edit::OnPage(child, Box::new(Edit::Cancel)),
        Edit::Place {
            kind: NodeKind::Pool,
            name: Some("他"),
            x: 0.,
            y: 0.,
        },
    ] {
        assert!(created.apply(Edit::OnPage(child, Box::new(edit))).is_err());
    }
    assert!(created.apply(Edit::Remove(child)).is_err());
    assert!(
        created
            .apply(Edit::OnPage(&id("Missing")?, Box::new(Edit::Cancel)))
            .is_err()
    );
    Ok(())
}

#[test]
fn external_pool_and_process_call_work_in_either_order() -> Result<(), EditRejection> {
    let pool = || Edit::Place {
        kind: NodeKind::Pool,
        name: Some("観測所"),
        x: 80.,
        y: 350.,
    };
    let call = || place(Target::Create(Kind::Process, "準備"));
    for (first, second) in [(pool(), call()), (call(), pool())] {
        let initial = EditSession::blank()?.apply(first)?;
        let mixed = initial.apply(second)?;
        let previous = mixed.undo().ok_or(Reject::UnknownNode)?;
        assert_eq!(previous.process(), initial.process());
        assert_eq!(
            previous.redo().as_ref().map(EditSession::process),
            Some(mixed.process())
        );
        assert_eq!(mixed.process().diagrams().count(), 2);
        assert_eq!(mixed.process().pools().count(), 1);
        let page = &id("Process_2")?;
        assert!(mixed.apply(Edit::OnPage(page, Box::new(pool()))).is_err());
        let child = mixed.apply(Edit::OnPage(
            page,
            Box::new(Edit::Place {
                kind: NodeKind::Task,
                name: Some("準備"),
                x: 40.,
                y: 60.,
            }),
        ))?;
        assert!(
            child
                .apply(Edit::Connect {
                    from: &id("Pool_1")?,
                    to: &id("Task_1")?
                })
                .is_err()
        );
        let removed = child.apply(Edit::Remove(&id("Pool_1")?))?;
        assert_eq!(removed.process().diagrams().count(), 2);
        assert_eq!(removed.process().pools().count(), 0);
    }
    Ok(())
}
