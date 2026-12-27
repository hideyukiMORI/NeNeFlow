use crate::{Edit, EditRejection, EditSession};
mod annotations;
mod boundary;
mod calls;
mod items;
mod link_pairs;
mod messages;
mod pools;
use flow_domain::{
    BranchRole, Condition, DiagramRejection as Reject, ElementId, Expression, FlowSource, NodeKind,
    Waypoint,
};

fn id(value: &str) -> Result<ElementId, EditRejection> {
    ElementId::parse(value).map_err(EditRejection::InvalidId)
}

fn embedded() -> Result<EditSession, EditRejection> {
    let s = EditSession::blank()?
        .apply(Edit::Place {
            kind: NodeKind::SubProcess,
            name: Some("出荷"),
            x: 0.,
            y: 0.,
        })?
        .place_task("配達", 640., 80.)?
        .place_task("検品", 50., 70.)?
        .place_task("梱包", 300., 70.)?;
    s.apply(Edit::Connect {
        from: &id("SubProcess_1")?,
        to: &id("Task_1")?,
    })?
    .apply(Edit::Connect {
        from: &id("Task_2")?,
        to: &id("Task_3")?,
    })
}

#[test]
fn annotation_source_move_remove_and_undo() -> Result<(), EditRejection> {
    use flow_domain::{Artifact, Bounds, EdgeLayout};
    let original = EditSession::blank()?.place_task("封入", 10., 10.)?;
    let task = id("Task_1")?;
    let target = id("Task_2")?;
    let points = [(79., 86.), (79., 130.), (120., 180.)]
        .into_iter()
        .map(|(x, y)| Waypoint::new(x, y))
        .collect::<Result<alloc::vec::Vec<_>, _>>()
        .map_err(EditRejection::InvalidLayout)?;
    let a = Artifact::Annotation {
        parent: None,
        id: target.clone(),
        text: None,
        explicit_plain: false,
        bounds: Bounds::new(50., 180., 140., 50.).map_err(EditRejection::InvalidLayout)?,
    };
    let link = Artifact::Association {
        parent: None,
        id: id("Flow_5")?,
        source: task.clone(),
        target,
        explicit_none: false,
        layout: EdgeLayout::new(points).map_err(EditRejection::InvalidLayout)?,
        shape_refs: (false, false),
    };
    let p = original
        .process()
        .clone()
        .with_artifacts(alloc::vec![a.clone(), link]);
    let session = EditSession::resume(p).ok_or(EditRejection::ReadOnly)?;
    let added = session.place_task("次の工程", 450., 140.)?;
    assert_eq!(added.process().nodes()[1].id(), &id("Task_3")?);
    let moved = session.apply(Edit::Move {
        id: &task,
        x: 32.,
        y: 10.,
    })?;
    let layout = moved.process().artifacts()[1]
        .layout()
        .ok_or(EditRejection::EmptyName)?;
    assert_ne!(layout.points()[0].x(), 79.);
    assert_eq!(layout.points()[1].y(), 130.);
    assert_eq!(layout.points()[2].x(), 120.);
    let removed = moved.apply(Edit::Remove(&task))?;
    assert_eq!(removed.process().artifacts(), &[a]);
    assert_eq!(removed.process().plane().count(), 1);
    assert_eq!(
        removed.undo().as_ref().map(EditSession::process),
        Some(moved.process())
    );
    assert_eq!(
        moved.undo().as_ref().map(EditSession::process),
        Some(session.process())
    );
    Ok(())
}

#[test]
fn subprocess_move_bends_and_cascade() -> Result<(), EditRejection> {
    let parent = id("SubProcess_1")?;
    let bend = Waypoint::new(255., 150.).map_err(EditRejection::InvalidLayout)?;
    let s = embedded()?.apply(Edit::SetBends {
        id: &id("Flow_2")?,
        bends: &[bend],
    })?;
    let moved = s.apply(Edit::Move {
        id: &parent,
        x: 20.,
        y: 30.,
    })?;
    let p = moved.process();
    assert_eq!(p.nodes()[1].bounds().map(|b| b.origin().x()), Some(70.));
    let layout = p.flows()[0].layout().ok_or(EditRejection::EmptyName)?;
    assert_eq!(
        (layout.points()[1].x(), layout.points()[1].y()),
        (275., 180.)
    );
    let removed = moved.apply(Edit::Remove(&parent))?;
    assert_eq!(removed.process().nodes().len(), 1);
    assert!(removed.process().flows().is_empty());
    assert_eq!(removed.undo().as_ref().map(EditSession::process), Some(p));
    Ok(())
}

#[test]
fn subprocess_limits_crossing_and_hidden_edits() -> Result<(), EditRejection> {
    let parent = id("SubProcess_1")?;
    let s = embedded()?;
    let inner = id("Task_2")?;
    let outer = id("Task_1")?;
    assert!(
        s.apply(Edit::Connect {
            from: &outer,
            to: &inner
        })
        .is_err()
    );
    assert!(
        s.apply(Edit::Move {
            id: &inner,
            x: 800.,
            y: 10.
        })
        .is_err()
    );
    assert!(
        s.apply(Edit::Reconnect {
            id: &id("Flow_2")?,
            from: &outer,
            to: &parent
        })
        .is_err()
    );
    let folded = s.apply(Edit::ToggleSubProcess(&parent))?;
    assert!(folded.place_task("隠れる工程", 210., 80.).is_err());
    assert_eq!(folded.process().visible_nodes().count(), 2);
    assert_eq!(folded.process().visible_flows().count(), 1);
    assert_eq!(
        folded.undo().as_ref().map(EditSession::process),
        Some(s.process())
    );
    Ok(())
}

#[test]
fn subprocess_prevents_outer_items_from_moving_inside() -> Result<(), EditRejection> {
    let s = embedded()?;
    let task = id("Task_1")?;
    let sub = id("SubProcess_1")?;
    assert!(
        s.apply(Edit::Move {
            id: &task,
            x: 260.,
            y: 95.
        })
        .is_err()
    );
    assert!(
        s.apply(Edit::Move {
            id: &sub,
            x: 500.,
            y: 5.
        })
        .is_err()
    );
    assert!(
        s.apply(Edit::Place {
            kind: NodeKind::SubProcess,
            name: None,
            x: 620.,
            y: 10.
        })
        .is_err()
    );
    assert!(
        s.apply(Edit::Move {
            id: &task,
            x: 850.,
            y: 95.
        })
        .is_ok()
    );
    Ok(())
}

#[test]
fn subplane_stays_fixed_during_lane_shift_and_undo() -> Result<(), EditRejection> {
    let sub = id("SubProcess_1")?;
    let closed = embedded()?.apply(Edit::ToggleSubProcess(&sub))?;
    let p = closed.process().clone().with_subplane(Some(sub.clone()));
    let s = EditSession::resume(p)
        .ok_or(EditRejection::ReadOnly)?
        .apply(Edit::AddLane("営業"))?
        .apply(Edit::AddLane("工場"))?;
    assert!(s.apply(Edit::ToggleSubProcess(&sub)).is_err());
    let moved = s.apply(Edit::ShiftLane {
        id: &id("Lane_1")?,
        up: false,
    })?;
    assert_ne!(moved.process().nodes()[0], s.process().nodes()[0]);
    assert_eq!(moved.process().nodes()[1], s.process().nodes()[1]);
    assert_eq!(moved.process().flows()[0], s.process().flows()[0]);
    let removed = moved.apply(Edit::Remove(&sub))?;
    assert!(removed.process().subplane().is_none());
    assert_eq!(
        removed.undo().as_ref().map(EditSession::process),
        Some(moved.process())
    );
    Ok(())
}

#[test]
fn subprocess_lane_shift_keeps_children_together() -> Result<(), EditRejection> {
    let s = embedded()?
        .apply(Edit::AddLane("営業"))?
        .apply(Edit::AddLane("工場"))?;
    let moved = s.apply(Edit::ShiftLane {
        id: &id("Lane_1")?,
        up: false,
    })?;
    let p = moved.process();
    assert_eq!(p.nodes()[1].bounds().map(|b| b.origin().y()), Some(278.));
    assert_eq!(p.nodes()[0].bounds().map(|b| b.origin().y()), Some(208.));
    assert!(p.lane_of(&p.nodes()[1]).is_none());
    assert_eq!(p.lane_of(&p.nodes()[0]).map(|l| l.name()), Some("営業"));
    Ok(())
}

#[test]
fn document_attributes_reserve_ids_after_resume() -> Result<(), EditRejection> {
    let root = flow_domain::Definitions::new(Some(id("Task_3")?), None, None, None);
    let p = EditSession::blank()?
        .process()
        .clone()
        .with_document_info(root, Some("出荷".into()));
    let s = EditSession::resume(p).ok_or(EditRejection::EmptyName)?;
    let placed = s.place_task("照合", 50., 80.)?;
    assert_eq!(placed.process().nodes()[0].id(), &id("Task_4")?);
    assert_eq!(placed.process().name(), Some("出荷"));
    assert_eq!(
        placed.undo().as_ref().map(EditSession::process),
        Some(s.process())
    );
    Ok(())
}

#[test]
fn label_style_reserves_id_after_resume() -> Result<(), EditRejection> {
    let style = flow_domain::LabelStyle::new(id("Task_3")?, None, None, [None; 4])
        .ok_or(EditRejection::EmptyName)?;
    let p = EditSession::blank()?
        .process()
        .clone()
        .with_styles(alloc::vec![style]);
    let s = EditSession::resume(p).ok_or(EditRejection::EmptyName)?;
    let placed = s.place_task("検品", 50., 80.)?;
    assert_eq!(placed.process().nodes()[0].id(), &id("Task_4")?);
    assert_eq!(
        placed.undo().as_ref().map(EditSession::process),
        Some(s.process())
    );
    Ok(())
}

fn messages() -> Result<EditSession, EditRejection> {
    purchase()?
        .apply(Edit::Place {
            kind: NodeKind::Pool,
            name: Some("取引先"),
            x: 80.,
            y: -160.,
        })?
        .apply(Edit::Connect {
            from: &id("Pool_1")?,
            to: &id("Task_1")?,
        })
}

#[test]
fn message_pool_port_in_preview_move_bend_and_undo() -> Result<(), EditRejection> {
    let mut s = EditSession::blank()?;
    for (kind, name, x, y) in [
        (NodeKind::Pool, "相手", 0., 0.),
        (NodeKind::SendTask, "照会", 10., 240.),
        (NodeKind::ReceiveTask, "回答", 180., 240.),
    ] {
        s = s.apply(Edit::Place {
            kind,
            name: Some(name),
            x,
            y,
        })?;
    }
    let (pool, send, receive) = (id("Pool_1")?, id("Task_1")?, id("Task_2")?);
    let preview = s.process().connection_layout(&send, &pool)?;
    let both = s
        .apply(Edit::Connect {
            from: &send,
            to: &pool,
        })?
        .apply(Edit::Connect {
            from: &pool,
            to: &receive,
        })?;
    assert_eq!(both.process().flows()[0].layout(), Some(&preview));
    assert_eq!(preview.points()[1].x(), 79.);
    let point = |session: &EditSession| {
        session.process().flows()[1]
            .layout()
            .map(|v| v.points()[0].x())
    };
    assert_eq!(point(&both), Some(249.));
    let moved = both.apply(Edit::Move {
        id: &receive,
        x: 150.,
        y: 240.,
    })?;
    assert_eq!(point(&moved), Some(219.));
    let bend = [Waypoint::new(223., 154.).map_err(EditRejection::InvalidLayout)?];
    let bent = moved.apply(Edit::SetBends {
        id: &id("Flow_2")?,
        bends: &bend,
    })?;
    assert_eq!(point(&bent), Some(223.));
    let undo = bent.undo().ok_or(EditRejection::ReadOnly)?;
    assert_eq!(undo.process(), moved.process());
    assert_eq!(
        undo.redo().as_ref().map(EditSession::process),
        Some(bent.process())
    );
    Ok(())
}

#[test]
fn message_history_keeps_links_and_protects_type() -> Result<(), EditRejection> {
    let s = messages()?;
    let pool = id("Pool_1")?;
    let task = id("Task_2")?;
    let link = id("Flow_6")?;
    assert!(s.process().flows().last().is_some_and(|f| f.is_message()));
    assert!(
        s.apply(Edit::Reconnect {
            id: &link,
            from: &id("Task_1")?,
            to: &task
        })
        .is_err()
    );
    assert!(
        s.apply(Edit::Connect {
            from: &pool,
            to: &id("Gateway_1")?
        })
        .is_err()
    );
    assert!(
        s.apply(Edit::Connect {
            from: &pool,
            to: &pool
        })
        .is_err()
    );
    assert!(
        s.apply(Edit::SetCondition {
            id: &link,
            expression: Some(Expression::new("x".into(), None))
        })
        .is_err()
    );
    Ok(())
}

#[test]
fn message_remove_pool_cascades_and_restores() -> Result<(), EditRejection> {
    let s = messages()?;
    let pool = id("Pool_1")?;
    let doc = s.apply(Edit::Connect {
        from: &id("Task_2")?,
        to: &pool,
    })?;
    assert!(doc.process().local_pool().is_some());
    let removed = doc.apply(Edit::Remove(&pool))?;
    assert_eq!(removed.process(), purchase()?.process());
    assert_eq!(
        removed.undo().as_ref().map(EditSession::process),
        Some(doc.process())
    );
    Ok(())
}

fn purchase() -> Result<EditSession, EditRejection> {
    let mut session = EditSession::blank()?
        .apply(Edit::Place {
            kind: NodeKind::Start,
            name: None,
            x: 36.0,
            y: 252.0,
        })?
        .place_task("申請する", 119.0, 232.0)?
        .apply(Edit::Place {
            kind: NodeKind::Exclusive,
            name: None,
            x: 308.0,
            y: 238.0,
        })?
        .place_task("部長承認", 430.0, 102.0)?
        .apply(Edit::Place {
            kind: NodeKind::End,
            name: None,
            x: 852.0,
            y: 252.0,
        })?;
    for (from, to) in [
        ("Start_1", "Task_1"),
        ("Task_1", "Gateway_1"),
        ("Gateway_1", "Task_2"),
        ("Gateway_1", "End_1"),
        ("Task_2", "End_1"),
    ] {
        session = session.apply(Edit::Connect {
            from: &id(from)?,
            to: &id(to)?,
        })?;
    }
    let bend = Waypoint::new(340.0, 140.0).map_err(EditRejection::InvalidLayout)?;
    session
        .apply(Edit::SetBends {
            id: &id("Flow_3")?,
            bends: &[bend],
        })?
        .apply(Edit::SetCondition {
            id: &id("Flow_3")?,
            expression: Some(Expression::new("金額 >= 500000".into(), Some("式".into()))),
        })?
        .apply(Edit::SetDefault {
            gateway: &id("Gateway_1")?,
            flow: Some(&id("Flow_4")?),
        })?
        .apply(Edit::OrderOutgoing {
            gateway: &id("Gateway_1")?,
            order: &[id("Flow_4")?, id("Flow_3")?],
        })
}

#[test]
fn message_task_authoring_checks_direction_and_history() -> Result<(), EditRejection> {
    let mut s = EditSession::blank()?;
    for (kind, name, x, y) in [
        (NodeKind::Pool, "取引先", 40., 0.),
        (NodeKind::SendTask, "照会する", 20., 180.),
        (NodeKind::ReceiveTask, "回答を受ける", 280., 180.),
    ] {
        s = s.apply(Edit::Place {
            kind,
            name: Some(name),
            x,
            y,
        })?;
    }
    let (pool, send, receive) = (id("Pool_1")?, id("Task_1")?, id("Task_2")?);
    assert!(
        s.apply(Edit::Connect {
            from: &pool,
            to: &send
        })
        .is_err()
    );
    assert!(
        s.apply(Edit::Connect {
            from: &receive,
            to: &pool
        })
        .is_err()
    );
    let reply = s
        .apply(Edit::Connect {
            from: &send,
            to: &pool,
        })?
        .apply(Edit::Connect {
            from: &pool,
            to: &receive,
        })?;
    let routed = reply.apply(Edit::Connect {
        from: &send,
        to: &receive,
    })?;
    assert_eq!(
        routed
            .process()
            .flows()
            .iter()
            .filter(|f| f.is_message())
            .count(),
        2
    );
    let undo = routed.undo().ok_or(EditRejection::ReadOnly)?;
    assert_eq!(undo.process(), reply.process());
    assert_eq!(
        undo.redo().as_ref().map(EditSession::process),
        Some(routed.process())
    );
    check_resumed_task_id(&routed)
}

fn check_resumed_task_id(routed: &EditSession) -> Result<(), EditRejection> {
    let session = EditSession::resume(routed.process().clone()).ok_or(EditRejection::ReadOnly)?;
    let more = session.place_task("完了", 480., 180.)?;
    let created = &more.process().nodes()[2];
    assert_eq!(created.kind(), NodeKind::Task);
    assert_eq!(created.id(), &id("Task_3")?);
    Ok(())
}

#[test]
fn unnamed_tasks_resume_move_name_and_undo() -> Result<(), EditRejection> {
    for kind in [
        NodeKind::Task,
        NodeKind::UserTask,
        NodeKind::ServiceTask,
        NodeKind::ManualTask,
        NodeKind::SendTask,
        NodeKind::ReceiveTask,
    ] {
        let task = id("Task")?;
        let blank = EditSession::blank()?;
        assert_eq!(
            blank.apply(Edit::Place {
                kind,
                name: None,
                x: 0.,
                y: 0.
            }),
            Err(EditRejection::EmptyName)
        );
        let node = flow_domain::FlowNode::from_bpmn(task.clone(), kind, None).with_bounds(
            kind.initial_bounds(0., 0.)
                .map_err(EditRejection::InvalidLayout)?,
        );
        let p = blank.process().clone().with_nodes(alloc::vec![node]);
        let loaded = EditSession::resume(p).ok_or(EditRejection::ReadOnly)?;
        let moved = loaded.apply(Edit::Move {
            id: &task,
            x: 100.,
            y: 80.,
        })?;
        assert_eq!(moved.process().nodes()[0].name(), None);
        assert_eq!(
            moved.apply(Edit::Rename {
                id: &task,
                name: Some(" ")
            }),
            Err(EditRejection::EmptyName)
        );
        let named = moved.apply(Edit::Rename {
            id: &task,
            name: Some("入力"),
        })?;
        let undo = named.undo().ok_or(EditRejection::ReadOnly)?;
        assert_eq!(undo.process(), moved.process());
        assert_eq!(undo.redo(), Some(named));
    }
    Ok(())
}

#[test]
fn typed_tasks_share_ids_connections_conditions_and_history() -> Result<(), EditRejection> {
    let mut s = EditSession::blank()?.place_task("受付", 0., 0.)?;
    for (kind, name, x) in [
        (NodeKind::UserTask, "承認する", 200.),
        (NodeKind::ServiceTask, "登録する", 400.),
        (NodeKind::ManualTask, "箱に詰める", 600.),
    ] {
        let place = |name| Edit::Place {
            kind,
            name,
            x,
            y: 0.,
        };
        assert_eq!(s.apply(place(Some(" "))), Err(EditRejection::EmptyName));
        let placed = s.apply(place(Some(name)))?;
        assert_eq!(
            placed.undo().as_ref().map(EditSession::process),
            Some(s.process())
        );
        s = placed;
    }
    assert_eq!(s.process().nodes()[1].kind(), NodeKind::UserTask);
    assert_eq!(s.process().nodes()[2].kind(), NodeKind::ServiceTask);
    for (from, to, line) in [
        ("Task_2", "Task_3", "Flow_1"),
        ("Task_3", "Task_1", "Flow_2"),
        ("Task_4", "Task_3", "Flow_3"),
    ] {
        s = s
            .apply(Edit::Connect {
                from: &id(from)?,
                to: &id(to)?,
            })?
            .apply(Edit::SetCondition {
                id: &id(line)?,
                expression: Some(Expression::new("ok".into(), None)),
            })?;
    }
    let renamed = s.apply(Edit::Rename {
        id: &id("Task_2")?,
        name: Some("確認"),
    })?;
    let removed = renamed.apply(Edit::Remove(&id("Task_3")?))?;
    assert!(removed.process().flows().is_empty());
    let restored = removed.undo().ok_or(EditRejection::EmptyName)?;
    assert_eq!(restored.process(), renamed.process());
    assert_eq!(restored.redo(), Some(removed));
    Ok(())
}

#[test]
fn inclusive_gateway_split_join_and_undo() -> Result<(), EditRejection> {
    let mut s = EditSession::blank()?;
    for (kind, name, x, y) in [
        (NodeKind::Inclusive, None, 40., 130.),
        (NodeKind::Task, Some("確認"), 220., 40.),
        (NodeKind::Task, Some("記録"), 220., 220.),
        (NodeKind::Inclusive, None, 460., 130.),
    ] {
        s = s.apply(Edit::Place { kind, name, x, y })?;
    }
    let split = id("Gateway_1")?;
    let join = id("Gateway_2")?;
    for task in [id("Task_1")?, id("Task_2")?] {
        s = s
            .apply(Edit::Connect {
                from: &split,
                to: &task,
            })?
            .apply(Edit::Connect {
                from: &task,
                to: &join,
            })?;
    }
    let named = s.apply(Edit::SetCondition {
        id: &id("Flow_1")?,
        expression: Some(Expression::new("review".into(), None)),
    })?;
    let edited = named.apply(Edit::SetDefault {
        gateway: &split,
        flow: Some(&id("Flow_3")?),
    })?;
    assert!(edited.process().flows()[2].is_default());
    assert_eq!(edited.process().nodes()[3].kind(), NodeKind::Inclusive);
    let restored = edited.undo().ok_or(EditRejection::EmptyName)?;
    assert_eq!(restored.process(), named.process());
    assert_eq!(restored.redo(), Some(edited));
    Ok(())
}

#[test]
fn parallel_gateway_retains_history_and_rejects_exclusive_rules() -> Result<(), EditRejection> {
    let s = purchase()?.apply(Edit::Place {
        kind: NodeKind::Parallel,
        name: None,
        x: 680.,
        y: 320.,
    })?;
    let gateway = id("Gateway_2")?;
    let s = s.apply(Edit::Connect {
        from: &gateway,
        to: &id("Task_1")?,
    })?;
    let flow = id("Flow_6")?;
    let named = s.apply(Edit::Rename {
        id: &gateway,
        name: Some("並行確認"),
    })?;
    let deleted = named.apply(Edit::Remove(&gateway))?;
    let restored = deleted.undo().ok_or(EditRejection::EmptyName)?;
    assert_eq!(restored.process(), named.process());
    assert_eq!(restored.redo(), Some(deleted));
    assert_eq!(
        s.apply(Edit::SetCondition {
            id: &flow,
            expression: Some(Expression::new("x".into(), None))
        }),
        Err(EditRejection::Diagram(Reject::InvalidCondition))
    );
    assert_eq!(
        s.apply(Edit::Reconnect {
            id: &id("Flow_3")?,
            from: &gateway,
            to: &id("Task_2")?
        }),
        Err(EditRejection::Diagram(Reject::InvalidCondition))
    );
    assert_eq!(
        s.apply(Edit::SetDefault {
            gateway: &gateway,
            flow: Some(&flow)
        }),
        Err(EditRejection::Diagram(Reject::InvalidDefault))
    );
    assert_eq!(
        s.apply(Edit::OrderOutgoing {
            gateway: &gateway,
            order: &[flow]
        }),
        Err(EditRejection::Diagram(Reject::InvalidOutgoing))
    );
    Ok(())
}

#[test]
fn removing_a_gateway_and_undo_restore_the_entire_diagram() -> Result<(), EditRejection> {
    let before = purchase()?;
    let deleted = before.apply(Edit::Remove(&id("Gateway_1")?))?;
    assert_eq!(deleted.process().nodes().len(), 4);
    let kept: alloc::vec::Vec<_> = deleted
        .process()
        .flows()
        .iter()
        .map(|f| f.id().as_str())
        .collect();
    assert_eq!(kept, ["Flow_1", "Flow_5"]);
    let restored = deleted.undo();
    assert_eq!(
        restored.as_ref().map(EditSession::process),
        Some(before.process())
    );
    assert_eq!(restored.and_then(|s| s.redo()), Some(deleted));
    Ok(())
}

#[test]
fn move_keeps_the_bend_and_updates_both_incident_edges() -> Result<(), EditRejection> {
    let before = purchase()?;
    let moved = before.apply(Edit::Move {
        id: &id("Task_2")?,
        x: 500.0,
        y: 102.0,
    })?;
    let flows = moved.process().flows();
    let points = flows[2].layout().map(|l| l.points()).unwrap_or(&[]);
    let coords: alloc::vec::Vec<_> = points.iter().map(|p| (p.x(), p.y())).collect();
    assert_eq!(coords, [(340.0, 238.0), (340.0, 140.0), (500.0, 140.0)]);
    assert_ne!(flows[4].layout(), before.process().flows()[4].layout());
    assert_eq!(
        moved.undo().as_ref().map(EditSession::process),
        Some(before.process())
    );
    Ok(())
}

#[test]
fn rejected_cancelled_and_unchanged_edits_preserve_redo() -> Result<(), EditRejection> {
    let first = purchase()?;
    let added = first.place_task("確認", 30.0, 0.0)?;
    assert!(added.can_undo());
    let back = added.undo().unwrap_or(first);
    let cancelled = back.apply(Edit::Cancel)?;
    assert_eq!(cancelled, back);
    assert_eq!(
        back.apply(Edit::Rename {
            id: &id("Task_1")?,
            name: Some("申請する")
        })?,
        back
    );
    assert_eq!(
        back.apply(Edit::Connect {
            from: &id("End_1")?,
            to: &id("Task_2")?
        }),
        Err(EditRejection::Diagram(Reject::InvalidSource))
    );
    assert_eq!(back.redo(), Some(added));
    let branch = back.place_task("別の操作", 30.0, 0.0)?;
    assert!(!branch.can_redo());
    assert_eq!(
        branch.process().nodes().last().map(|n| n.id().as_str()),
        Some("Task_4")
    );
    Ok(())
}

fn assert_branch(origin: &FlowSource, role: BranchRole, doc: usize, order: usize) {
    assert!(matches!(origin, FlowSource::Branch {
        role: actual, document, outgoing: Some(rank), ..
    } if actual == &role && document.get() == doc && rank.get() == order));
}

#[test]
fn reconnect_preserves_condition_and_reindexes_old_gateway() -> Result<(), EditRejection> {
    let before = purchase()?;
    let old = &before.process().flows()[2];
    assert_branch(old.origin(), BranchRole::Regular, 1, 2);
    let after = before.apply(Edit::Reconnect {
        id: old.id(),
        from: &id("Task_1")?,
        to: &id("End_1")?,
    })?;
    let flow = &after.process().flows()[2];
    assert_eq!(flow.condition(), Condition::Expression("金額 >= 500000"));
    assert_eq!(flow.language(), Some("式"));
    assert_eq!(flow.target().as_str(), "End_1");
    assert_eq!(flow.source().as_str(), "Task_1");
    assert_eq!(
        flow.layout().map(|l| &l.points()[1]),
        old.layout().map(|l| &l.points()[1])
    );
    assert_branch(
        after.process().flows()[3].origin(),
        BranchRole::Default,
        1,
        1,
    );
    Ok(())
}

#[test]
fn invalid_references_conditions_and_orders_are_atomic() -> Result<(), EditRejection> {
    let s = purchase()?;
    let original = s.clone();
    let gate = id("Gateway_1")?;
    let regular = id("Flow_3")?;
    let default = id("Flow_4")?;
    for order in [
        alloc::vec![regular.clone()],
        alloc::vec![regular.clone(), regular.clone()],
        alloc::vec![regular.clone(), id("Flow_1")?],
    ] {
        assert_eq!(
            s.apply(Edit::OrderOutgoing {
                gateway: &gate,
                order: &order
            }),
            Err(EditRejection::Diagram(Reject::InvalidOutgoing))
        );
    }
    assert_eq!(
        s.apply(Edit::SetDefault {
            gateway: &gate,
            flow: Some(&regular)
        }),
        Err(EditRejection::Diagram(Reject::InvalidDefault))
    );
    assert_eq!(
        s.apply(Edit::SetCondition {
            id: &default,
            expression: Some(Expression::new("x".into(), None))
        }),
        Err(EditRejection::Diagram(Reject::InvalidCondition))
    );
    assert_eq!(
        s.apply(Edit::Reconnect {
            id: &regular,
            from: &id("Start_1")?,
            to: &id("End_1")?
        }),
        Err(EditRejection::Diagram(Reject::InvalidCondition))
    );
    assert_eq!(
        s.apply(Edit::Connect {
            from: &gate,
            to: &id("Start_1")?
        }),
        Err(EditRejection::Diagram(Reject::InvalidTarget))
    );
    assert_eq!(
        s.apply(Edit::Move {
            id: &id("missing")?,
            x: 0.0,
            y: 0.0
        }),
        Err(EditRejection::Diagram(Reject::UnknownNode))
    );
    assert_eq!(s, original);
    Ok(())
}

#[test]
fn a_self_loop_has_distinct_ports_and_can_be_removed() -> Result<(), EditRejection> {
    let task = EditSession::blank()?.place_task("再確認", 0.0, 0.0)?;
    let node = task.process().nodes()[0].id();
    let connected = task.apply(Edit::Connect {
        from: node,
        to: node,
    })?;
    let flow = &connected.process().flows()[0];
    let points = flow.layout().map(|layout| layout.points()).unwrap_or(&[]);
    assert_eq!(points.len(), 5);
    assert_ne!(points.first(), points.last());
    let removed = connected.apply(Edit::Remove(flow.id()))?;
    assert_eq!(removed.process(), task.process());
    assert_eq!(
        removed.undo().as_ref().map(EditSession::process),
        Some(connected.process())
    );
    Ok(())
}

#[test]
fn activity_default_switch_undo_and_reconnect() -> Result<(), EditRejection> {
    let source = id("Task_1")?;
    let mut s = EditSession::blank()?
        .place_task("受付", 0., 80.)?
        .place_task("確認", 240., 0.)?
        .place_task("記録", 240., 160.)?;
    for target in ["Task_2", "Task_3"] {
        s = s.apply(Edit::Connect {
            from: &source,
            to: &id(target)?,
        })?;
    }
    let first = s.apply(Edit::SetDefault {
        gateway: &source,
        flow: Some(&id("Flow_1")?),
    })?;
    let second = first.apply(Edit::SetDefault {
        gateway: &source,
        flow: Some(&id("Flow_2")?),
    })?;
    assert!(!second.process().flows()[0].is_default());
    assert!(second.process().flows()[1].is_default());
    let restored = second.undo().ok_or(EditRejection::EmptyName)?;
    assert_eq!(restored.process(), first.process());
    assert_eq!(restored.redo().as_ref(), Some(&second));
    let moved = second.apply(Edit::Reconnect {
        id: &id("Flow_2")?,
        from: &id("Task_2")?,
        to: &id("Task_3")?,
    })?;
    assert!(!moved.process().flows()[1].is_default());
    assert_eq!(
        moved.undo().as_ref().map(EditSession::process),
        Some(second.process())
    );
    Ok(())
}

#[test]
fn changing_the_default_is_a_single_undoable_edit() -> Result<(), EditRejection> {
    let gateway = id("Gateway_1")?;
    let flow = id("Flow_3")?;
    let cleared = purchase()?.apply(Edit::SetCondition {
        id: &flow,
        expression: None,
    })?;
    let changed = cleared.apply(Edit::SetDefault {
        gateway: &gateway,
        flow: Some(&flow),
    })?;
    assert_branch(
        changed.process().flows()[2].origin(),
        BranchRole::Default,
        1,
        2,
    );
    assert_branch(
        changed.process().flows()[3].origin(),
        BranchRole::Regular,
        2,
        1,
    );
    assert_eq!(
        changed.undo().as_ref().map(EditSession::process),
        Some(cleared.process())
    );
    let deleted = changed.apply(Edit::Remove(&flow))?;
    assert_branch(
        deleted.process().flows()[2].origin(),
        BranchRole::Regular,
        1,
        1,
    );
    Ok(())
}

#[test]
fn condition_text_and_language_round_trip_through_history() -> Result<(), EditRejection> {
    let before = purchase()?;
    let changed = before.apply(Edit::SetCondition {
        id: &id("Flow_3")?,
        expression: Some(Expression::new("金額 >= 1000000".into(), None)),
    })?;
    let flow = &changed.process().flows()[2];
    assert_eq!(flow.condition(), Condition::Expression("金額 >= 1000000"));
    assert_eq!(flow.language(), None);
    let restored = changed.undo();
    assert_eq!(
        restored.as_ref().map(EditSession::process),
        Some(before.process())
    );
    assert_eq!(restored.and_then(|s| s.redo()), Some(changed));
    Ok(())
}

#[test]
fn names_and_membership_survive_undo_for_every_kind() -> Result<(), EditRejection> {
    let session = purchase()?;
    for value in ["Start_1", "End_1", "Task_1", "Gateway_1", "Flow_3"] {
        let target = id(value)?;
        let renamed = session.apply(Edit::Rename {
            id: &target,
            name: Some("新名称"),
        })?;
        assert_ne!(session.process(), renamed.process());
        let deleted = renamed.apply(Edit::Remove(&target))?;
        assert_eq!(
            deleted.undo().as_ref().map(EditSession::process),
            Some(renamed.process())
        );
    }
    assert_eq!(
        session.apply(Edit::Rename {
            id: &id("Task_1")?,
            name: None
        }),
        Err(EditRejection::EmptyName)
    );
    Ok(())
}

#[test]
fn uneven_lane_history_and_gap() -> Result<(), EditRejection> {
    use flow_domain::{Bounds, Lane};
    let row = id("Row")?;
    let lanes = alloc::vec![
        Lane::new(
            row.clone(),
            "上",
            Bounds::new(0., 0., 500., 120.).map_err(EditRejection::InvalidLayout)?
        )?,
        Lane::new(
            id("Review")?,
            "下",
            Bounds::new(0., 180., 500., 240.).map_err(EditRejection::InvalidLayout)?
        )?,
    ];
    let p = EditSession::blank()?.process().clone().with_lanes(lanes)?;
    let start = EditSession::resume(p).ok_or(EditRejection::ReadOnly)?;
    let changed = start.apply(Edit::ShiftLane {
        id: &row,
        up: false,
    })?;
    let undo = changed.undo().ok_or(EditRejection::ReadOnly)?;
    assert_eq!(undo.process(), start.process());
    assert_eq!(undo.redo().as_ref(), Some(&changed));
    let added = changed.apply(Edit::AddLane("追加"))?;
    assert_eq!(added.process().lanes()[2].bounds().height(), 120.);
    let removed = added.apply(Edit::Remove(&row))?;
    assert_eq!(removed.process().lanes().len(), 2);
    let gap = start.apply(Edit::Place {
        kind: NodeKind::Task,
        name: Some("外"),
        x: 160.,
        y: 120.,
    })?;
    assert_eq!(gap.process().lane_of(&gap.process().nodes()[0]), None);
    assert_eq!(
        gap.apply(Edit::ShiftLane {
            id: &row,
            up: false
        }),
        Err(EditRejection::Diagram(Reject::InvalidLane))
    );
    Ok(())
}

#[test]
fn transfer_and_lane_reorder_are_individually_reversible() -> Result<(), EditRejection> {
    let original = purchase()?
        .apply(Edit::AddLane("申請者"))?
        .apply(Edit::AddLane("承認者"))?;
    let task = id("Task_2")?;
    let moved = original.apply(Edit::Move {
        id: &task,
        x: 430.,
        y: 260.,
    })?;
    assert_transfer(&original, &moved)?;
    assert_swap(&original, &moved)
}
fn owner(s: &EditSession) -> Option<ElementId> {
    s.process()
        .lane_of(&s.process().nodes()[3])
        .map(|l| l.id().clone())
}
fn assert_transfer(original: &EditSession, moved: &EditSession) -> Result<(), EditRejection> {
    assert_eq!(owner(original), Some(id("Lane_1")?));
    assert_eq!(owner(moved), Some(id("Lane_2")?));
    let undo = moved.undo().ok_or(EditRejection::EmptyName)?;
    assert_eq!(undo.process(), original.process());
    assert_eq!(undo.redo(), Some(moved.clone()));
    Ok(())
}
fn assert_swap(original: &EditSession, moved: &EditSession) -> Result<(), EditRejection> {
    let second = id("Lane_2")?;
    let swapped = moved.apply(Edit::ShiftLane {
        id: &second,
        up: true,
    })?;
    assert_eq!(owner(&swapped), Some(second.clone()));
    assert_eq!(swapped.process().lanes()[0].id(), &second);
    let bend = swapped.process().flows()[2]
        .layout()
        .map(|l| l.points()[1].y());
    assert_eq!(bend, Some(-68.));
    for (a, b) in original
        .process()
        .flows()
        .iter()
        .zip(swapped.process().flows())
    {
        assert_eq!(a.origin(), b.origin());
        assert_eq!(a.target(), b.target());
        assert_eq!(a.condition(), b.condition());
    }
    assert_eq!(
        swapped.undo().as_ref().map(EditSession::process),
        Some(moved.process())
    );
    let back = swapped.apply(Edit::ShiftLane {
        id: &second,
        up: false,
    })?;
    assert_eq!(back.process(), moved.process());
    assert_lane_removal(&swapped, &second)
}
fn assert_lane_removal(swapped: &EditSession, id: &ElementId) -> Result<(), EditRejection> {
    let removed = swapped.apply(Edit::Remove(id))?;
    assert_eq!(owner(&removed), None);
    assert_eq!(removed.process().nodes(), swapped.process().nodes());
    assert_eq!(removed.process().flows(), swapped.process().flows());
    Ok(())
}

#[test]
fn align_respects_lane_boundaries_and_rejects_overlaps() -> Result<(), EditRejection> {
    let s = EditSession::blank()?
        .apply(Edit::AddLane("審査"))?
        .apply(Edit::AddLane("発注"))?
        .place_task("確認", 0., 42.)?
        .place_task("発注", 0., 170.)?;
    let lane = id("Lane_1")?;
    let aligned = s.apply(Edit::AlignLane(&lane))?;
    let nodes = aligned.process().nodes();
    assert_eq!(nodes[0].bounds().map(|b| b.origin().y()), Some(66.));
    assert_eq!(nodes[1], s.process().nodes()[1]);
    let overlap = s.place_task("重なる", 2., 5.)?;
    assert_eq!(
        overlap.apply(Edit::AlignLane(&lane)),
        Err(EditRejection::Diagram(Reject::AlignmentOverlap))
    );
    let resumed = EditSession::resume(s.process().clone()).ok_or(EditRejection::EmptyName)?;
    let added = resumed.apply(Edit::AddLane("出荷"))?;
    assert_eq!(added.process().lanes()[2].id(), &id("Lane_3")?);
    assert_eq!(
        EditSession::inspect(s.process().clone()).apply(Edit::AddLane("不可")),
        Err(EditRejection::ReadOnly)
    );
    Ok(())
}
