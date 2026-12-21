use super::includes_condition_change;
use flow_domain::{ChangeSet, Condition::Absent, Condition::Expression};

#[test]
fn threshold_and_route_do_not_cancel_each_other() {
    let change = ChangeSet::compare(
        Expression("amount >= 1000000"),
        Expression("amount >= 500000"),
        &[(0, 0), (1, 1)],
        &[(0, 0), (2, 1)],
    );
    assert_eq!(change, ChangeSet::ConditionAndLayout);
    assert!(includes_condition_change(&change));
}

#[test]
fn rerouting_preserves_the_condition() {
    let change = ChangeSet::compare(Expression("承認"), Expression("承認"), &(1, 2), &(2, 2));
    assert_eq!(change, ChangeSet::LayoutOnly);
    assert!(!includes_condition_change(&change));
}

#[test]
fn missing_and_empty_are_distinct() {
    let change = ChangeSet::compare(Absent, Expression(""), &(), &());
    assert_eq!(change, ChangeSet::ConditionOnly);
    assert!(includes_condition_change(&change));
}

#[test]
fn identical_pair() {
    let change = ChangeSet::compare(Absent, Absent, &(), &());
    assert_eq!(change, ChangeSet::Unchanged);
    assert!(!includes_condition_change(&change));
}

use crate::{FlowReview, Origin, ReviewRejection, review_flows};
use alloc::vec;
use flow_domain::{ElementId, InvalidId, Process, SequenceFlow};

#[test]
fn error_refs_change_needs_confirmation() -> Result<(), InvalidId> {
    use flow_domain::{FlowNode, NodeKind, RootDefinition};
    let diagram = |key: &str| -> Result<Process, InvalidId> {
        let id = ElementId::parse(key)?;
        let mut node = FlowNode::new(ElementId::parse("e")?, NodeKind::End, None);
        assert!(node.define_error(None, Some(id.clone())));
        Ok(Process::new(Some(ElementId::parse("p")?), None, vec![])
            .with_nodes(vec![node])
            .with_roots(
                vec![RootDefinition::Error {
                    id,
                    name: None,
                    code: None,
                }],
                vec![],
            ))
    };
    let old = diagram("Order")?;
    let new = diagram("Notice")?;
    let result = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(result.is_ok_and(|r| {
        let text = alloc::format!("{r}");
        r.pending_count() == 3
            && text.matches("共通定義 ID").count() == 2
            && text.contains("旧版　定義なし")
            && text.contains("新版　定義なし")
            && text.contains("エラーの参照先")
            && text.contains("Order")
            && text.contains("Notice")
            && !text.contains("所属先")
    }));
    Ok(())
}

#[test]
fn link_event_change_needs_confirmation() -> Result<(), InvalidId> {
    use flow_domain::{FlowNode, IntermediateEvent, NodeKind};
    let diagram = |key: &str| -> Result<Process, InvalidId> {
        let mut node = FlowNode::new(
            ElementId::parse("e")?,
            NodeKind::Intermediate(IntermediateEvent::Throw),
            None,
        );
        assert!(node.define_link(None, key));
        Ok(Process::new(Some(ElementId::parse("p")?), None, vec![]).with_nodes(vec![node]))
    };
    let old = diagram("Order")?;
    let new = diagram("Notice")?;
    let result = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(result.is_ok_and(|r| {
        let text = alloc::format!("{r}");
        r.pending_count() == 1
            && text.contains("リンクの定義名")
            && text.contains("Order")
            && text.contains("Notice")
            && !text.contains("所属先")
    }));
    Ok(())
}

#[test]
fn signal_refs_change_needs_confirmation() -> Result<(), InvalidId> {
    use flow_domain::{FlowNode, IntermediateEvent, NodeKind, RootDefinition};
    let diagram = |key: &str| -> Result<Process, InvalidId> {
        let id = ElementId::parse(key)?;
        let mut node = FlowNode::new(
            ElementId::parse("e")?,
            NodeKind::Intermediate(IntermediateEvent::Throw),
            None,
        );
        assert!(node.define_signal(None, Some(id.clone())));
        Ok(Process::new(Some(ElementId::parse("p")?), None, vec![])
            .with_nodes(vec![node])
            .with_roots(vec![RootDefinition::Signal { id, name: None }], vec![]))
    };
    let old = diagram("Order")?;
    let new = diagram("Notice")?;
    let result = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(result.is_ok_and(|r| {
        let text = alloc::format!("{r}");
        r.pending_count() == 3
            && text.matches("共通定義 ID").count() == 2
            && text.contains("旧版　定義なし")
            && text.contains("新版　定義なし")
            && text.contains("シグナルの参照先")
            && text.contains("Order")
            && text.contains("Notice")
            && !text.contains("所属先")
    }));
    Ok(())
}

#[test]
fn message_refs_change_needs_confirmation() -> Result<(), InvalidId> {
    use flow_domain::{FlowNode, IntermediateEvent, NodeKind, RootDefinition};
    let diagram = |key: &str| -> Result<Process, InvalidId> {
        let id = ElementId::parse(key)?;
        let mut node = FlowNode::new(
            ElementId::parse("e")?,
            NodeKind::Intermediate(IntermediateEvent::Throw),
            None,
        );
        assert!(node.define_message(None, Some(id.clone())));
        Ok(Process::new(Some(ElementId::parse("p")?), None, vec![])
            .with_nodes(vec![node])
            .with_roots(vec![RootDefinition::Message { id, name: None }], vec![]))
    };
    let old = diagram("Order")?;
    let new = diagram("Notice")?;
    let result = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(result.is_ok_and(|r| {
        let text = alloc::format!("{r}");
        r.pending_count() == 3
            && text.matches("共通定義 ID").count() == 2
            && text.contains("旧版　定義なし")
            && text.contains("新版　定義なし")
            && text.contains("参照先")
            && text.contains("Order")
            && text.contains("Notice")
            && !text.contains("所属先")
    }));
    Ok(())
}

#[test]
fn escalation_refs_change_needs_confirmation() -> Result<(), InvalidId> {
    use flow_domain::{BoundaryEvent, FlowNode, NodeKind, RootDefinition};
    let diagram = |key: &str| -> Result<Process, InvalidId> {
        let id = ElementId::parse(key)?;
        let mut node = FlowNode::new(
            ElementId::parse("e")?,
            NodeKind::Boundary(BoundaryEvent::Unknown),
            None,
        );
        assert!(node.define_escalation(None, Some(id.clone())));
        Ok(Process::new(Some(ElementId::parse("p")?), None, vec![])
            .with_nodes(vec![node])
            .with_roots(
                vec![RootDefinition::Escalation {
                    id,
                    name: None,
                    code: None,
                }],
                vec![],
            ))
    };
    let old = diagram("Order")?;
    let new = diagram("Notice")?;
    let result = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(result.is_ok_and(|r| {
        let text = alloc::format!("{r}");
        r.pending_count() == 3
            && text.matches("共通定義 ID").count() == 2
            && text.contains("旧版　定義なし")
            && text.contains("新版　定義なし")
            && text.contains("エスカレーションの参照先")
            && text.contains("Order")
            && text.contains("Notice")
            && !text.contains("所属先")
    }));
    Ok(())
}

#[test]
fn conditional_event_expression_change_needs_confirmation() -> Result<(), InvalidId> {
    use flow_domain::{EventExpression, EventExpressionKind, FlowNode, NodeKind};
    let process = Process::new(Some(ElementId::parse("p")?), None, vec![]);
    let id = ElementId::parse("wait")?;
    let diagram = |value: &str| {
        let mut n = FlowNode::new(id.clone(), NodeKind::ConditionalStart, None);
        assert!(n.set_event_expression(EventExpression {
            kind: EventExpressionKind::Condition,
            text: value.into(),
            id: None,
            formal: true,
            language: None
        }));
        process.clone().with_nodes(vec![n])
    };
    let old = diagram("x > 1");
    let new = diagram("x > 2");
    let result = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(result.is_ok_and(|r| {
        let text = alloc::format!("{r}");
        r.pending_count() == 1
            && text.contains("x > 1")
            && text.contains("x > 2")
            && text.contains("イベント条件式")
    }));
    Ok(())
}

#[test]
fn timer_event_expression_change_needs_confirmation() -> Result<(), InvalidId> {
    use flow_domain::{EventExpression, EventExpressionKind, FlowNode, NodeKind};
    let process = Process::new(Some(ElementId::parse("p")?), None, vec![]);
    let id = ElementId::parse("wait")?;
    let diagram = |value: &str| {
        let mut n = FlowNode::new(id.clone(), NodeKind::TimerStart, None);
        assert!(n.set_event_expression(EventExpression {
            kind: EventExpressionKind::Duration,
            text: value.into(),
            id: None,
            formal: true,
            language: None
        }));
        process.clone().with_nodes(vec![n])
    };
    let old = diagram("PT30M");
    let new = diagram("PT60M");
    let result = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(result.is_ok_and(|r| {
        let text = alloc::format!("{r}");
        r.pending_count() == 1
            && text.contains("PT30M")
            && text.contains("PT60M")
            && text.contains("タイマー式")
    }));
    Ok(())
}

#[test]
fn loop_markers_change_needs_confirmation() -> Result<(), InvalidId> {
    use flow_domain::{ActivityLoop, FlowNode, LoopKind, NodeKind};
    let p = Process::new(Some(ElementId::parse("Main")?), None, vec![]);
    let n = FlowNode::new(ElementId::parse("Task")?, NodeKind::Task, None);
    let version = |sequential| {
        let mut node = n.clone();
        assert!(node.define_loop(ActivityLoop {
            id: None,
            kind: LoopKind::MultiInstance { sequential }
        }));
        p.clone().with_nodes(vec![node])
    };
    let old = version(None);
    let new = version(Some(true));
    let result = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(result.is_ok_and(|report| {
        let body = alloc::format!("{report}");
        report.pending_count() == 1
            && body.contains("反復の種類")
            && body.contains("逐次")
            && body.contains("既定の並列")
    }));
    Ok(())
}

#[test]
fn call_activity_reference_changes_are_pending() -> Result<(), InvalidId> {
    use flow_domain::{CallKind, FlowNode, NodeKind};
    let p = Process::new(Some(ElementId::parse("Process")?), None, vec![]);
    let mut n = FlowNode::new(
        ElementId::parse("Call")?,
        NodeKind::CallActivity(CallKind::Task),
        None,
    );
    n.set_call(CallKind::Task, ElementId::parse("First")?);
    let old = p.clone().with_nodes(vec![n.clone()]);
    n.set_call(CallKind::Task, ElementId::parse("Second")?);
    let new = p.with_nodes(vec![n]);
    let r = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(r.is_ok_and(|report| {
        let body = alloc::format!("{report}");
        report.pending_count() == 1
            && body.contains("呼出先が変わりました")
            && body.contains("First")
            && body.contains("Second")
    }));
    Ok(())
}

#[test]
fn collaboration_review_keeps_process_identity_guard() -> Result<(), InvalidId> {
    let mut task = flow_domain::FlowNode::new(
        ElementId::parse("Activity")?,
        flow_domain::NodeKind::Task,
        None,
    );
    let doc = Process::new(None, None, vec![]);
    task.set_process_scope(Some(alloc::sync::Arc::new(ElementId::parse("A")?)));
    let old = doc.clone().with_nodes(vec![task.clone()]);
    task.set_process_scope(Some(alloc::sync::Arc::new(ElementId::parse("B")?)));
    let new = doc.with_nodes(vec![task]);
    let review = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert_eq!(review, Err(crate::ReviewRejection::MissingProcessId));
    Ok(())
}

#[test]
fn boundary_defaults_still_detect_host_and_attachment_changes() -> Result<(), InvalidId> {
    use flow_domain::{Attachment, BoundaryEvent, FlowNode, NodeKind};
    let node = FlowNode::new(
        ElementId::parse("timeout")?,
        NodeKind::Boundary(BoundaryEvent::Timer),
        None,
    );
    let attach = |id| {
        node.clone().with_attachment(Some(Attachment {
            activity: id,
            cancel: None,
            parallel: None,
        }))
    };
    let a = attach(ElementId::parse("task_a")?);
    let b = attach(ElementId::parse("task_b")?);
    assert!(!a.same_attachment(&b));
    assert!(!a.same_attachment(&node));
    assert!(!node.same_attachment(&b));
    assert!(node.same_attachment(&node));
    Ok(())
}

#[test]
fn boundary_event_interrupt_change_needs_confirmation() -> Result<(), InvalidId> {
    use flow_domain::{Attachment, BoundaryEvent, FlowNode, NodeKind};
    let n = FlowNode::new(
        ElementId::parse("e")?,
        NodeKind::Boundary(BoundaryEvent::Message),
        None,
    );
    let host = ElementId::parse("Task")?;
    let p = Process::new(Some(ElementId::parse("p")?), None, vec![]);
    let diagram = |cancel| {
        p.clone()
            .with_nodes(vec![n.clone().with_attachment(Some(Attachment {
                activity: host.clone(),
                cancel: Some(cancel),
                parallel: None,
            }))])
    };
    let old = diagram(true);
    let new = diagram(false);
    let r = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(r.is_ok_and(|report| {
        let body = alloc::format!("{report}");
        report.pending_count() == 1
            && body.contains("境界メッセージ")
            && body.contains("割込 あり")
            && body.contains("割込 なし")
            && body.contains("Task")
    }));
    Ok(())
}

#[test]
fn message_tasks_compared() -> Result<(), InvalidId> {
    use flow_domain::{FlowNode, NodeKind};
    let process = Process::new(Some(ElementId::parse("p")?), None, vec![]);
    let id = ElementId::parse("e")?;
    let diagram = |kind| {
        process
            .clone()
            .with_nodes(vec![FlowNode::new(id.clone(), kind, None)])
    };
    let new = diagram(NodeKind::ReceiveTask);
    for kind in [NodeKind::SendTask, NodeKind::Task] {
        let old = diagram(kind);
        let result = review_flows(
            &crate::ReviewSession::<(), ()>::empty().begin(),
            &old,
            &new,
            Origin::ConfirmedSame,
        );
        assert!(
            result.is_ok_and(
                |r| r.pending_count() == 1 && alloc::format!("{r}").contains("受信タスク")
            )
        );
    }
    Ok(())
}

#[test]
fn inclusive_gateway_compared() -> Result<(), InvalidId> {
    use flow_domain::{FlowNode, NodeKind};
    let process = Process::new(Some(ElementId::parse("p")?), None, vec![]);
    let id = ElementId::parse("e")?;
    let diagram = |kind| {
        process
            .clone()
            .with_nodes(vec![FlowNode::new(id.clone(), kind, None)])
    };
    let new = diagram(NodeKind::Inclusive);
    for kind in [NodeKind::Exclusive, NodeKind::Parallel] {
        let old = diagram(kind);
        let result = review_flows(
            &crate::ReviewSession::<(), ()>::empty().begin(),
            &old,
            &new,
            Origin::ConfirmedSame,
        );
        assert!(result.is_ok_and(
            |r| r.pending_count() == 1 && alloc::format!("{r}").contains("包含分岐・合流")
        ));
    }
    Ok(())
}

#[test]
fn event_gateway_compared() -> Result<(), InvalidId> {
    use flow_domain::{FlowNode, NodeKind};
    let process = Process::new(Some(ElementId::parse("p")?), None, vec![]);
    let id = ElementId::parse("e")?;
    let diagram = |kind| {
        process
            .clone()
            .with_nodes(vec![FlowNode::new(id.clone(), kind, None)])
    };
    let new = diagram(NodeKind::EventBased);
    for kind in [NodeKind::Exclusive, NodeKind::Parallel] {
        let old = diagram(kind);
        let result = review_flows(
            &crate::ReviewSession::<(), ()>::empty().begin(),
            &old,
            &new,
            Origin::ConfirmedSame,
        );
        assert!(result.is_ok_and(
            |r| r.pending_count() == 1 && alloc::format!("{r}").contains("イベントベース分岐")
        ));
    }
    Ok(())
}

#[test]
fn terminate_end_compared_with_both_other_endings() -> Result<(), InvalidId> {
    use flow_domain::{FlowNode, NodeKind};
    let process = Process::new(Some(ElementId::parse("p")?), None, vec![]);
    let id = ElementId::parse("e")?;
    let diagram = |kind| {
        process
            .clone()
            .with_nodes(vec![FlowNode::new(id.clone(), kind, None)])
    };
    let new = diagram(NodeKind::TerminateEnd);
    for kind in [NodeKind::End, NodeKind::MessageEnd] {
        let old = diagram(kind);
        let result = review_flows(
            &crate::ReviewSession::<(), ()>::empty().begin(),
            &old,
            &new,
            Origin::ConfirmedSame,
        );
        assert!(result.is_ok_and(
            |r| r.pending_count() == 1 && alloc::format!("{r}").contains("強制終了イベント")
        ));
    }
    Ok(())
}

#[test]
fn message_event_end_differs_from_plain_end() -> Result<(), InvalidId> {
    use flow_domain::{FlowNode, NodeKind};
    let process = Process::new(Some(ElementId::parse("p")?), None, vec![]);
    let id = ElementId::parse("e")?;
    let diagram = |kind| {
        process
            .clone()
            .with_nodes(vec![FlowNode::new(id.clone(), kind, None)])
    };
    let old = diagram(NodeKind::End);
    let new = diagram(NodeKind::MessageEnd);
    let result = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(
        result.is_ok_and(
            |r| r.pending_count() == 1 && alloc::format!("{r}").contains("メッセージ終了")
        )
    );
    Ok(())
}

#[test]
fn intermediate_direction_change_needs_confirmation() -> Result<(), InvalidId> {
    use flow_domain::{FlowNode, IntermediateEvent as Event, NodeKind};
    let id = ElementId::parse("event")?;
    let process = ElementId::parse("p")?;
    let diagram = |kind| {
        Process::new(Some(process.clone()), None, vec![]).with_nodes(vec![FlowNode::new(
            id.clone(),
            NodeKind::Intermediate(kind),
            None,
        )])
    };
    let old = diagram(Event::MessageCatch);
    let new = diagram(Event::MessageThrow);
    let result = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(result.is_ok_and(|r| r.pending_count() == 1
        && alloc::format!("{r}").contains("メッセージ受信")
        && alloc::format!("{r}").contains("メッセージ送出")));
    Ok(())
}

#[test]
fn exclusive_marker_is_reported_as_layout() -> Result<(), InvalidId> {
    let n = flow_domain::FlowNode::new(
        ElementId::parse("sub")?,
        flow_domain::NodeKind::Exclusive,
        None,
    );
    let p = Process::new(Some(ElementId::parse("p")?), None, vec![]);
    let old = p.clone().with_nodes(vec![n.clone()]);
    let new = p.with_nodes(vec![n.with_explicit_marker(Some(false))]);
    let result = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(
        result.is_ok_and(|r| r.count(crate::ChangeKind::Layout) == 1
            && alloc::format!("{r}").contains("×を非表示"))
    );
    Ok(())
}

#[test]
fn subprocess_visibility_is_reported_as_layout() -> Result<(), InvalidId> {
    let n = flow_domain::FlowNode::new(
        ElementId::parse("sub")?,
        flow_domain::NodeKind::SubProcess,
        None,
    );
    let p = Process::new(Some(ElementId::parse("p")?), None, vec![]);
    let old = p.clone().with_nodes(vec![n.clone()]);
    let new = p.with_nodes(vec![n.with_collapsed(true)]);
    let result = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(
        result.is_ok_and(|r| r.count(crate::ChangeKind::Layout) == 1
            && alloc::format!("{r}").contains("折りたたみ"))
    );
    Ok(())
}

#[test]
fn subprocess_parent_change_needs_confirmation() -> Result<(), InvalidId> {
    let sub = ElementId::parse("sub")?;
    let node = flow_domain::FlowNode::new(
        ElementId::parse("child")?,
        flow_domain::NodeKind::Task,
        None,
    );
    let parent = flow_domain::FlowNode::new(sub.clone(), flow_domain::NodeKind::SubProcess, None);
    let p = Process::new(Some(ElementId::parse("p")?), None, vec![]);
    let old = p.clone().with_nodes(vec![parent.clone(), node.clone()]);
    let new = p.with_nodes(vec![parent, node.with_parent(Some(sub))]);
    let result = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(
        result.is_ok_and(|r| r.pending_count() == 1 && alloc::format!("{r}").contains("所属先"))
    );
    Ok(())
}

#[test]
fn label_bounds_only_are_layout_changes() -> Result<(), flow_domain::DiagramRejection> {
    let id = |s| ElementId::parse(s).map_err(|_| flow_domain::DiagramRejection::UnknownNode);
    let n = flow_domain::FlowNode::new(
        id("start")?,
        flow_domain::NodeKind::Start,
        Some("受注".into()),
    );
    let f = route("f", "e", None, None).map_err(|_| flow_domain::DiagramRejection::UnknownNode)?;
    let old = Process::new(Some(id("p")?), None, vec![f.clone()]).with_nodes(vec![n.clone()]);
    let b = flow_domain::Bounds::new(4., 230., 76., 24.)?;
    let new = Process::new(
        Some(id("p")?),
        None,
        vec![f.with_label_bounds(Some(b.clone()))],
    )
    .with_nodes(vec![n.with_label_bounds(Some(b))]);
    let result = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(result.is_ok_and(|r| r.count(crate::ChangeKind::Layout) == 2
        && alloc::format!("{r}").matches("ラベル (4, 230)").count() == 2));
    Ok(())
}

fn route(
    id: &str,
    target: &str,
    text: Option<&str>,
    language: Option<&str>,
) -> Result<SequenceFlow, InvalidId> {
    Ok(SequenceFlow::new(
        ElementId::parse(id)?,
        flow_domain::FlowSource::Node(ElementId::parse("start")?),
        ElementId::parse(target)?,
        text.map(|value| flow_domain::Expression::new(value.into(), language.map(Into::into))),
    ))
}

#[test]
fn stable_order_and_reversal() -> Result<(), InvalidId> {
    let id = ElementId::parse("p")?;
    let old = Process::new(
        Some(id.clone()),
        None,
        vec![
            route("z", "end", None, None)?,
            route("a", "one", Some("100"), None)?,
        ],
    );
    let new = Process::new(
        Some(id),
        None,
        vec![
            route("a", "two", Some("50"), None)?,
            route("m", "end", None, None)?,
        ],
    );
    let rows = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(
        rows.as_ref().is_ok_and(|report| report.pending_count() == 2
            && report.old_limits().unevaluated_conditions() == 1)
    );
    assert!(
        matches!(rows.as_ref().map(|report| report.rows()), Ok([FlowReview::Matched(pair), FlowReview::NewOnly(_), FlowReview::OldOnly(_)])
        if pair.condition_changed() && pair.target_changed() && !pair.source_changed())
    );
    assert!(
        matches!(review_flows(&crate::ReviewSession::<(),()>::empty().begin(),&new,&old,Origin::ConfirmedSame).as_ref().map(|report| report.rows()), Ok([FlowReview::Matched(pair), FlowReview::OldOnly(_), FlowReview::NewOnly(_)])
        if pair.old_flow().condition() == Expression("50") && pair.new_flow().condition() == Expression("100"))
    );
    Ok(())
}

#[test]
fn sequence_attributes_distinguish_omission_and_ids() -> Result<(), InvalidId> {
    let id = ElementId::parse("p")?;
    let base = route("a", "end", Some("x"), None)?;
    let old = Process::new(Some(id.clone()), None, vec![base.clone()]);
    let new = Process::new(
        Some(id),
        None,
        vec![base.with_sequence_attributes(Some(false), Some(ElementId::parse("Expr_1")?))],
    );
    let result = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(result.is_ok_and(|r| {
        let text = alloc::format!("{r}");
        r.changes().count() == 2
            && text.contains("条件式ID")
            && text.contains("Expr_1")
            && text.contains("即時指定")
            && text.contains("false")
            && text.contains("指定なし")
    }));
    Ok(())
}

#[test]
fn distinguish_inherited_and_explicit_languages() -> Result<(), InvalidId> {
    let id = ElementId::parse("p")?;
    let old = Process::new(
        Some(id.clone()),
        Some("first".into()),
        vec![
            route("a", "end", Some("x"), None)?,
            route("b", "end", None, None)?,
            route("c", "end", Some("x"), None)?,
        ],
    );
    let new = Process::new(
        Some(id),
        Some("second".into()),
        vec![
            route("c", "end", Some("x"), Some("first"))?,
            route("b", "end", None, None)?,
            route("a", "end", Some("x"), None)?,
        ],
    );
    let rows = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(
        matches!(rows.as_ref().map(|report| report.rows()), Ok([FlowReview::Matched(a),FlowReview::Matched(b),FlowReview::Matched(c)])
        if !a.condition_changed() && a.effective_language_changed() && !a.explicit_language_changed()
        && !b.effective_language_changed() && !c.effective_language_changed() && c.explicit_language_changed())
    );
    Ok(())
}

#[test]
fn uncertain_identity_is_never_matched() -> Result<(), InvalidId> {
    let id = ElementId::parse("p")?;
    let process = Process::new(Some(id.clone()), None, vec![]);
    let other = Process::new(Some(ElementId::parse("q")?), None, vec![]);
    let missing = Process::new(None, None, vec![]);
    let duplicate = Process::new(
        Some(id),
        None,
        vec![
            route("a", "end", None, None)?,
            route("a", "end", None, None)?,
        ],
    );
    assert_eq!(
        review_flows(
            &crate::ReviewSession::<(), ()>::empty().begin(),
            &process,
            &process,
            Origin::Unconfirmed
        ),
        Err(ReviewRejection::UnconfirmedOrigin)
    );
    assert_eq!(
        review_flows(
            &crate::ReviewSession::<(), ()>::empty().begin(),
            &process,
            &other,
            Origin::ConfirmedSame
        ),
        Err(ReviewRejection::DifferentProcess)
    );
    assert_eq!(
        review_flows(
            &crate::ReviewSession::<(), ()>::empty().begin(),
            &missing,
            &missing,
            Origin::ConfirmedSame
        ),
        Err(ReviewRejection::MissingProcessId)
    );
    assert_eq!(
        review_flows(
            &crate::ReviewSession::<(), ()>::empty().begin(),
            &process,
            &duplicate,
            Origin::ConfirmedSame
        ),
        Err(ReviewRejection::DuplicateFlowId)
    );
    Ok(())
}

#[test]
fn isolate_branch_changes() -> Result<(), InvalidId> {
    use core::num::NonZeroUsize;
    use flow_domain::{BranchRole, FlowSource};
    let source = |role, outgoing| -> Result<SequenceFlow, InvalidId> {
        Ok(SequenceFlow::new(
            ElementId::parse("f")?,
            FlowSource::Branch {
                id: ElementId::parse("g")?,
                role,
                document: NonZeroUsize::MIN,
                outgoing,
            },
            ElementId::parse("end")?,
            None,
        ))
    };
    let old = Process::new(
        Some(ElementId::parse("p")?),
        None,
        vec![source(BranchRole::Regular, Some(NonZeroUsize::MIN))?],
    );
    let new = Process::new(
        Some(ElementId::parse("p")?),
        None,
        vec![source(BranchRole::Default, NonZeroUsize::new(2))?],
    );
    let rows = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(
        matches!(rows.as_ref().map(|report| report.rows()), Ok([FlowReview::Matched(pair)]) if !pair.condition_changed()
        && pair.branch_change().is_some_and(|change| change.default_changed() && change.outgoing_order_changed() && !change.document_order_changed()))
    );
    Ok(())
}

#[test]
fn change_kinds_share_order_and_counts() -> Result<(), InvalidId> {
    use crate::ChangeKind;
    let id = ElementId::parse("p")?;
    let old = Process::new(
        Some(id.clone()),
        None,
        vec![
            route("a", "one", Some("x"), None)?,
            route("b", "end", None, None)?,
        ],
    );
    let new = Process::new(
        Some(id),
        None,
        vec![
            route("a", "two", Some("x"), Some("lang"))?,
            route("c", "end", None, None)?,
        ],
    );
    let result = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(result.is_ok_and(|report| {
        report.pending_count() == 2
            && report.count(ChangeKind::Condition) == 0
            && report.changes().map(|item| item.kind()).eq([
                ChangeKind::Language,
                ChangeKind::Target,
                ChangeKind::Pending,
                ChangeKind::Pending,
            ])
    }));
    assert!(
        review_flows(
            &crate::ReviewSession::<(), ()>::empty().begin(),
            &old,
            &old,
            Origin::ConfirmedSame
        )
        .is_ok_and(|report| report.changes().next().is_none())
    );
    Ok(())
}

#[test]
fn japanese_report_preserves_input_boundaries() -> Result<(), InvalidId> {
    use alloc::string::ToString;
    let id = ElementId::parse("p")?;
    let old = Process::new(
        Some(id.clone()),
        None,
        vec![
            route("a", "one", None, None)?,
            route("b", "two", None, None)?,
        ],
    );
    let new = Process::new(
        Some(id),
        None,
        vec![
            route("a", "one", Some(""), None)?,
            route("c", "two", Some("行\n次"), None)?,
        ],
    );
    let rows = review_flows(
        &crate::ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(rows.is_ok_and(|report| {
        let text = report.to_string();
        text.contains("旧版　ID \"a\"　条件なし")
            && text.contains("新版　ID \"a\"　\"\"")
            && text.contains("旧版だけに ID \"b\"")
            && text.contains("新版だけに ID \"c\"")
            && text.contains("対応確認待ち 2件")
            && text == report.to_string()
    }));
    let changed = Process::new(
        Some(ElementId::parse("p")?),
        None,
        vec![route("a", "one", Some("日本語\n\"次\""), None)?],
    );
    assert!(
        review_flows(
            &crate::ReviewSession::<(), ()>::empty().begin(),
            &changed,
            &old,
            Origin::ConfirmedSame
        )
        .is_ok_and(|report| report
            .to_string()
            .contains(r#"旧版　ID "a"　"日本語\n\"次\"""#))
    );
    Ok(())
}

#[test]
fn cancelled_comparison_is_not_an_empty_result() {
    let mut session = crate::ReviewSession::<(), ()>::empty();
    let request = session.begin();
    session.cancel();
    let process = Process::new(None, None, vec![]);
    assert_eq!(
        review_flows(&request, &process, &process, Origin::ConfirmedSame),
        Err(ReviewRejection::Cancelled)
    );
}
