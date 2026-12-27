use super::{Failure, read_bpmn, write_bpmn};
use crate::XmlRejection;
use alloc::{string::String, vec, vec::Vec};
use flow_domain::{
    Bounds, Condition, DiagramRejection, ElementId, Expression, FlowNode, FlowSource, NodeKind,
    Process, SequenceFlow, Waypoint,
};
use std::fs::File;
use std::io::Read;

mod item_types;
mod process_pages;

fn comparison_report<'a>(
    old: &'a Process,
    new: &'a Process,
) -> Result<flow_review::ReviewReport<'a>, Failure> {
    let mut session = flow_review::ReviewSession::<(), ()>::empty();
    flow_review::review_flows(
        &session.begin(),
        old,
        new,
        flow_review::Origin::ConfirmedSame,
    )
    .map_err(|_| Failure::RoundTripMismatch)
}

#[test]
fn parent_lane_review_compares_the_whole_assignment_once() -> Result<(), Failure> {
    use flow_review::ChangeKind;
    let sample = sample_file("fixtures/child-lanes.bpmn")?;
    let (old, _) = super::inspect(sample.as_bytes())?;
    for change in [
        sample.replace("営業", "管理"),
        sample.replace("Sales", "Office2"),
        sample.replace("営業", "管理").replace("審査", "経理"),
    ] {
        let (new, _) = super::inspect(change.as_bytes())?;
        let report = comparison_report(&old, &new)?;
        let text = alloc::format!("{}", report.without_layout());
        assert_eq!(report.count(ChangeKind::Lane), 2);
        assert_eq!(report.changes().count(), 2);
        assert_eq!(text.matches("親レーン ID").count(), 4);
        assert!(text.contains(r#"旧版　"営業" / "審査"　タスク "承認""#));
        assert!(
            text.contains(r#"旧版　親レーン ID "Sales"　レーン ID "Review"　工程 ID "Approve""#)
        );
        assert!(text.contains("管理") || text.contains("Office2"));
    }
    Ok(())
}

#[test]
fn parent_lane_review_shows_added_and_removed_levels() -> Result<(), Failure> {
    use flow_review::ChangeKind;
    let flat = sample_file("fixtures/uneven-lanes.bpmn")?;
    let children = sample_file("fixtures/child-lanes.bpmn")?;
    let (a, _) = super::inspect(flat.as_bytes())?;
    let (b, _) = super::inspect(children.as_bytes())?;
    for report in [comparison_report(&a, &b)?, comparison_report(&b, &a)?] {
        let text = alloc::format!("{}", report.without_layout());
        assert_eq!(report.count(ChangeKind::Lane), 2);
        assert_eq!(text.matches("親レーン ID").count(), 2);
        assert_eq!(
            text.matches(r#"レーン ID "Row"　工程 ID "Check""#).count(),
            2
        );
        assert_eq!(text.matches(r#""準備"　タスク"#).count(), 2);
    }
    Ok(())
}

#[test]
fn parent_lane_review_excludes_independent_rows_and_columns() -> Result<(), Failure> {
    use flow_review::ChangeKind;
    for file in [
        "fixtures/sibling-lanes.bpmn",
        "fixtures/vertical-children.bpmn",
    ] {
        let xml = sample_file(file)?;
        let (a, _) = super::inspect(xml.as_bytes())?;
        let (b, _) = super::inspect(xml.replace("修理担当", "整備担当").as_bytes())?;
        let report = comparison_report(&a, &b)?;
        let text = alloc::format!("{}", report.without_layout());
        assert_eq!(report.count(ChangeKind::Lane), 2);
        assert!(text.contains("整備担当"));
        assert!(text.contains("早番") && text.contains("遅番"));
        assert!(!text.contains("完了確認") && !text.contains("Done"));
    }
    Ok(())
}

#[test]
fn lane_review_rename_and_assignment_survive_layout_filter() -> Result<(), Failure> {
    use flow_review::{ChangeKind, LayoutVisibility};
    let sample = sample_file("fixtures/uneven-lanes.bpmn")?;
    let (old, _) = super::inspect(sample.as_bytes())?;
    let renamed = sample
        .replace("審査", "経理")
        .replace("y=\"300\" width=\"100\"", "y=\"340\" width=\"100\"");
    let (new, _) = super::inspect(renamed.as_bytes())?;
    let report = comparison_report(&old, &new)?;
    assert_eq!(report.count(ChangeKind::Layout), 1);
    assert_eq!(report.count(ChangeKind::Lane), 1);
    assert_eq!(report.visible_changes(LayoutVisibility::Hidden).count(), 1);
    let text = alloc::format!("{}", report.without_layout());
    assert!(text.contains("工程の所属レーン"));
    assert!(text.contains(r#"旧版　"審査"　タスク "承認""#));
    assert!(text.contains(r#"新版　"経理"　タスク "承認""#));
    assert_eq!(
        text.matches(r#"レーン ID "Review"　工程 ID "Approve""#)
            .count(),
        2
    );
    let (shifted, _) = super::inspect(renamed.replace("経理", "審査").as_bytes())?;
    assert_eq!(
        comparison_report(&old, &shifted)?.count(ChangeKind::Lane),
        0
    );
    Ok(())
}

#[test]
fn lane_review_distinguishes_equal_names_and_unknown_identity() -> Result<(), Failure> {
    use flow_review::ChangeKind;
    let sample = sample_file("fixtures/uneven-lanes.bpmn")?.replace("審査", "準備");
    let (old, _) = super::inspect(sample.as_bytes())?;
    let (other, _) = super::inspect(sample.replace("Review", "Accounts").as_bytes())?;
    let report = comparison_report(&old, &other)?;
    assert_eq!(report.count(ChangeKind::Lane), 1);
    let text = alloc::format!("{report}");
    assert!(text.contains(r#"レーン ID "Review""#));
    assert!(text.contains(r#"レーン ID "Accounts""#));
    let changed = sample
        .replace("Review", "Accounts")
        .replace("<task id=\"Approve\"", "<userTask id=\"Approve\"");
    let (conflict, _) = super::inspect(changed.as_bytes())?;
    let uncertain = comparison_report(&old, &conflict)?;
    assert_eq!(uncertain.count(ChangeKind::Lane), 0);
    assert_eq!(uncertain.pending_count(), 1);
    Ok(())
}

#[test]
fn lane_review_keeps_assignments_for_swaps_and_reports_removal() -> Result<(), Failure> {
    use flow_review::ChangeKind;
    let sample = sample_file("fixtures/uneven-lanes.bpmn")?;
    let (old, _) = super::inspect(sample.as_bytes())?;
    let free = old
        .clone()
        .with_lanes(alloc::vec![])
        .map_err(|_| Failure::RoundTripMismatch)?;
    let removed = comparison_report(&old, &free)?;
    assert_eq!(removed.count(ChangeKind::Lane), 2);
    assert_eq!(comparison_report(&free, &old)?.count(ChangeKind::Lane), 2);
    assert!(alloc::format!("{removed}").contains("所属レーンを確認できません"));
    let id = key("Approve")?;
    let moved = old
        .moved(&id, 310., 80.)
        .map_err(|_| Failure::RoundTripMismatch)?;
    let changed = comparison_report(&old, &moved)?;
    assert_eq!(changed.count(ChangeKind::Lane), 1);
    let reordered = old
        .shift_lane(&key("Review")?, true)
        .map_err(|_| Failure::RoundTripMismatch)?;
    assert_eq!(
        comparison_report(&old, &reordered)?.count(ChangeKind::Lane),
        0
    );
    Ok(())
}

#[test]
fn outer_notes_follow_the_visible_task_without_moving_the_note() -> Result<(), Failure> {
    let input = sample_file("fixtures/outer-notes.bpmn")?;
    for (shown, expected) in [("true", vec!["Guide", "Note"]), ("false", vec!["Note"])] {
        let text = input.replace(
            "isExpanded=\"true\"",
            &alloc::format!(r#"isExpanded="{shown}""#),
        );
        let (p, access) = super::inspect(text.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(p.limits().unsupported_diagram(), 0);
        assert_eq!(
            p.visible_artifacts()
                .map(|a| a.id().as_str())
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(p.artifacts().len(), 2);
        assert!(p.artifacts().iter().all(|a| a.parent().is_none()));
        assert_eq!(p.artifacts()[0].layout().map(|l| l.points().len()), Some(2));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn outer_notes_reject_unrelated_di_and_hidden_non_tasks() -> Result<(), Failure> {
    let sample = sample_file("fixtures/outer-notes.bpmn")?;
    for changed in [
        sample.replace(
            "sourceElement=\"FlowDI_S_Task_1\"",
            "sourceElement=\"FlowDI_S_Task_2\"",
        ),
        sample.replace("targetElement=\"Box\"", "targetElement=\"FlowDI_S_Task_2\""),
        sample
            .replace(
                "sourceRef=\"Task_1\" targetRef=\"Note\"",
                "sourceRef=\"Start_2\" targetRef=\"Note\"",
            )
            .replace(
                "sourceElement=\"FlowDI_S_Task_1\"",
                "sourceElement=\"FlowDI_S_Start_2\"",
            ),
    ] {
        let (p, _) = super::inspect(changed.as_bytes())?;
        assert_eq!(p.limits().unsupported_diagram(), 1);
        assert_eq!(p.artifacts().len(), 1);
        assert_eq!(p.artifacts()[0].id(), &key("Note")?);
    }
    Ok(())
}

#[test]
fn outer_notes_require_a_shared_process() -> Result<(), Failure> {
    let sample=sample_file("fixtures/partners.bpmn")?.replace("</bpmndi:BPMNPlane>",r#"
        <bpmndi:BPMNShape id="Box" bpmnElement="Note"><dc:Bounds x="200" y="25" width="100" height="24"/></bpmndi:BPMNShape>
        <bpmndi:BPMNEdge id="Wire" bpmnElement="Guide"><di:waypoint x="225" y="108"/><di:waypoint x="225" y="49"/></bpmndi:BPMNEdge>
        </bpmndi:BPMNPlane>"#);
    let link = r#"<bpmn:association id="Guide" sourceRef="Send" targetRef="Note"/>"#;
    let note = r#"<bpmn:textAnnotation id="Note"/>"#;
    let both = alloc::format!("{link}{note}");
    for (first, last, n) in [
        (link, note, 1),
        (note, link, 1),
        ("", both.as_str(), 1),
        (both.as_str(), "", 2),
    ] {
        let changed = sample
            .replace(
                r#"<bpmn:startEvent id="Start"/>"#,
                &alloc::format!(r#"<bpmn:startEvent id="Start"/>{first}"#),
            )
            .replace(
                r#"<bpmn:endEvent id="Done"/>"#,
                &alloc::format!(r#"<bpmn:endEvent id="Done"/>{last}"#),
            );
        let (p, _) = super::inspect(changed.as_bytes())?;
        assert_eq!(p.artifacts().len(), n);
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn inner_annotations_keep_text_and_parent_after_closing_child() -> Result<(), Failure> {
    use flow_domain::Artifact;
    let input = sample_file("fixtures/inner-annotations.bpmn")?;
    let (p, access) = super::inspect(input.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert!(p.names_only());
    let inner = key("SubProcess_2")?;
    let outer = key("SubProcess_1")?;
    let parents: Vec<_> = p.artifacts().iter().map(Artifact::parent).collect();
    assert_eq!(
        parents,
        [Some(&inner), Some(&inner), Some(&outer), Some(&outer)]
    );
    let names: Vec<_> = p
        .artifacts()
        .iter()
        .filter_map(|item| {
            if let Artifact::Annotation { text, .. } = item {
                text.as_deref()
            } else {
                None
            }
        })
        .collect();
    assert_eq!(names, ["箱 & 数量", "倉庫で照合"]);
    assert_eq!(p.visible_artifacts().count(), 4);
    let changed = p
        .renamed(&key("Task_1")?, Some("数量を確認"))
        .map_err(Failure::Edit)?;
    let copy = read_bpmn(&write_bpmn(&changed)?)?;
    assert_eq!(changed, copy);
    assert_eq!(comparison_report(&p, &copy)?.changes().count(), 1);
    Ok(())
}

#[test]
fn inner_annotations_follow_folded_ancestors() -> Result<(), Failure> {
    let input = sample_file("fixtures/inner-annotations.bpmn")?;
    for (level, expected) in [(1, vec![]), (2, vec!["Outside", "Guide"])] {
        let changed = input.replace(
            &alloc::format!(r#"bpmnElement="SubProcess_{level}" isExpanded="true""#),
            &alloc::format!(r#"bpmnElement="SubProcess_{level}" isExpanded="false""#),
        );
        let (p, _) = super::inspect(changed.as_bytes())?;
        assert_eq!(p.artifacts().len(), 4);
        assert_eq!(
            p.visible_artifacts()
                .map(|a| a.id().as_str())
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    }
    Ok(())
}

#[test]
fn inner_annotations_omit_cross_scope_links() -> Result<(), Failure> {
    let input = sample_file("fixtures/inner-annotations.bpmn")?;
    for (from, to) in [
        (
            r#"id="Guide" sourceRef="SubProcess_2""#,
            r#"id="Guide" sourceRef="Task_1""#,
        ),
        (r#"targetRef="Outside""#, r#"targetRef="Details""#),
    ] {
        let changed = input.replace(from, to);
        assert_ne!(changed, input);
        let (p, _) = super::inspect(changed.as_bytes())?;
        assert_eq!(p.visible_artifacts().count(), 3);
        assert!(!p.visible_artifacts().any(|a| a.id().as_str() == "Guide"));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn nested_review_restores_enclosing_scope() -> Result<(), Failure> {
    let text = sample_file("fixtures/nested.bpmn")?;
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert!(p.names_only());
    let inner = key("SubProcess_2")?;
    let outer = key("SubProcess_1")?;
    assert_eq!(p.nodes()[2].parent(), Some(&outer));
    assert_eq!(p.nodes()[4].parent(), Some(&inner));
    assert_eq!(p.nodes()[5].parent(), Some(&outer));
    assert_eq!(p.nodes()[7].parent(), None);
    let parents: Vec<_> = p.flows().iter().map(SequenceFlow::parent).collect();
    assert_eq!(
        parents,
        [Some(&inner), Some(&outer), Some(&outer), None, None]
    );
    assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    Ok(())
}

#[test]
fn nested_review_hides_descendants_and_their_routes() -> Result<(), Failure> {
    let text = sample_file("fixtures/nested.bpmn")?;
    for (level, counts) in [(1, (3, 2)), (2, (6, 4))] {
        let input = text.replace(
            &alloc::format!(r#"bpmnElement="SubProcess_{level}" isExpanded="true""#),
            &alloc::format!(r#"bpmnElement="SubProcess_{level}" isExpanded="false""#),
        );
        assert_ne!(input, text);
        let (p, _access) = super::inspect(input.as_bytes())?;
        assert_eq!((p.nodes().len(), p.flows().len()), (8, 5));
        assert_eq!(
            (p.visible_nodes().count(), p.visible_flows().count()),
            counts
        );
    }
    Ok(())
}

#[test]
fn nested_review_refuses_cross_scope_connections() -> Result<(), Failure> {
    let text = sample_file("fixtures/nested.bpmn")?;
    for (from, to, reason) in [
        (
            r#"sourceRef="SubProcess_2""#,
            r#"sourceRef="Task_1""#,
            XmlRejection::InvalidSource,
        ),
        (
            r#"targetRef="Task_1""#,
            r#"targetRef="Task_2""#,
            XmlRejection::InvalidTarget,
        ),
        (
            r#"targetRef="SubProcess_1""#,
            r#"targetRef="SubProcess_2""#,
            XmlRejection::InvalidTarget,
        ),
        (
            "<bpmn:serviceTask ",
            r#"<bpmn:boundaryEvent id="Bad" attachedToRef="Task_1"/><bpmn:serviceTask "#,
            XmlRejection::InvalidTarget,
        ),
    ] {
        let changed = text.replace(from, to);
        assert_ne!(changed, text);
        assert!(
            matches!(super::inspect(changed.as_bytes()),Err(Failure::Xml(e)) if e.reason()==&reason)
        );
    }
    Ok(())
}

#[test]
fn loop_markers_survive_edit_and_fold() -> Result<(), Failure> {
    use flow_domain::{LoopKind, LoopMarker};
    let input = sample_file("fixtures/loops.bpmn")?
        .replace(r#"isSequential="true""#, r#"isSequential="1""#);
    let (p, access) = super::inspect(input.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let values: Vec<_> = p
        .nodes()
        .iter()
        .filter_map(FlowNode::activity_loop)
        .collect();
    assert_eq!(values[0].kind, LoopKind::MultiInstance { sequential: None });
    assert_eq!(values[0].kind.marker(), LoopMarker::Parallel);
    assert_eq!(values[1].kind.marker(), LoopMarker::Sequential);
    assert_eq!(
        values[2].kind,
        LoopKind::Standard {
            test_before: Some(true)
        }
    );
    assert_eq!(values[2].kind.marker(), LoopMarker::Standard);
    for name in ["Batch", "Items", "Check"] {
        assert!(p.document_ids().any(|id| id.as_str() == name));
    }
    let edited = p
        .renamed(&key("Task_1")?, Some("箱を検品"))
        .map_err(Failure::Edit)?;
    let folded = edited
        .toggled(&key("SubProcess_1")?)
        .map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&folded)?)?, folded);
    Ok(())
}

#[test]
fn loop_markers_preserve_explicit_false_and_omitted_flags() -> Result<(), Failure> {
    let input = sample_file("fixtures/loops.bpmn")?
        .replace(r#"isSequential="true""#, r#"isSequential="0""#)
        .replace(r#"testBefore="true""#, r#"testBefore="false""#);
    let (p, access) = super::inspect(input.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let bytes = write_bpmn(&p)?;
    let xml = core::str::from_utf8(&bytes).map_err(|_| Failure::InvalidText)?;
    assert_eq!(xml.matches(r#"isSequential="false""#).count(), 1);
    assert!(xml.contains(r#"testBefore="false""#));
    assert_eq!(read_bpmn(&bytes)?, p);
    Ok(())
}

#[test]
fn loop_markers_keep_conditions_and_conflicts_read_only() -> Result<(), Failure> {
    let input = sample_file("fixtures/loops.bpmn")?;
    for (from, to) in [
        (r#"isSequential="true""#, r#"isSequential="bad""#),
        (r#"testBefore="true""#, r#"loopMaximum="3""#),
        (
            r#"id="Batch"/>"#,
            r#"id="Batch"/><bpmn:standardLoopCharacteristics/>"#,
        ),
        (
            r#"id="Batch"/>"#,
            r#"id="Batch"><bpmn:loopCardinality>3</bpmn:loopCardinality></bpmn:multiInstanceLoopCharacteristics>"#,
        ),
        (
            r#"id="Start_1"/>"#,
            r#"id="Start_1"><bpmn:standardLoopCharacteristics/></bpmn:startEvent>"#,
        ),
    ] {
        let xml = input.replace(from, to);
        assert_ne!(xml, input);
        let (p, access) = super::inspect(xml.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    assert!(super::inspect(input.replace(r#"id="Batch""#, r#"id="Items""#).as_bytes()).is_err());
    Ok(())
}

#[test]
fn global_calls_edit_and_round_trip_local_references() -> Result<(), Failure> {
    use flow_domain::CallKind;
    let text = sample_file("fixtures/global-calls.bpmn")?
        .replace(
            "<bpmn:definitions ",
            r#"<bpmn:definitions xmlns:t="urn:example:calls" "#,
        )
        .replace(r#"calledElement="Archive""#, r#"calledElement="t:Archive""#);
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let (before, after) = p.root_definitions();
    assert_eq!(
        before[0].global_call(),
        Some((&key("Approval")?, CallKind::UserTask))
    );
    assert_eq!(
        after[0].global_call(),
        Some((&key("Archive")?, CallKind::Task))
    );
    let id = key("Confirm")?;
    let moved = p.moved(&id, 100., 110.).map_err(Failure::Edit)?;
    let changed = moved
        .renamed(&id, Some("承認依頼"))
        .map_err(Failure::Edit)?;
    let bytes = write_bpmn(&changed)?;
    let saved = core::str::from_utf8(&bytes).map_err(|_| Failure::InvalidText)?;
    assert!(saved.contains(r#"calledElement="Archive""#));
    assert!(saved.contains("承認 &amp; 確認"));
    assert_eq!(read_bpmn(&bytes)?, changed);
    let deleted = changed.removed(&id).map_err(Failure::Edit)?;
    assert_eq!(deleted.root_definitions(), p.root_definitions());
    assert_eq!(read_bpmn(&write_bpmn(&deleted)?)?, deleted);
    Ok(())
}

#[test]
fn global_calls_protect_unsupported_targets_and_metadata() -> Result<(), Failure> {
    let text = sample_file("fixtures/global-calls.bpmn")?;
    for input in [
        text.replace(r#" calledElement="Archive""#, ""),
        text.replace(r#"calledElement="Archive""#, r#"calledElement="Main""#),
        text.replace(
            "<bpmn:globalUserTask ",
            r#"<bpmn:globalUserTask implementation="custom" "#,
        ),
        text.replace(
            r#"name="記録"/>"#,
            r#"name="記録"><bpmn:documentation>keep</bpmn:documentation></bpmn:globalTask>"#,
        ),
        text.replace(
            "<bpmn:callActivity ",
            r#"<bpmn:callActivity startQuantity="2" "#,
        ),
    ] {
        assert_ne!(input, text);
        let (p, access) = super::inspect(input.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn global_calls_reject_invalid_ids_and_mismatched_kinds() -> Result<(), Failure> {
    let text = sample_file("fixtures/global-calls.bpmn")?;
    let (p, _) = super::inspect(text.as_bytes())?;
    for input in [
        text.replace(r#"id="Approval""#, r#"id="Run""#),
        text.replace(r#"calledElement="Approval""#, r#"calledElement="Run""#),
        text.replace(r#"calledElement="Archive""#, r#"calledElement="Unknown""#),
    ] {
        assert!(super::inspect(input.as_bytes()).is_err());
    }
    let (_, after) = p.root_definitions();
    let wrong = flow_domain::RootDefinition::GlobalTask {
        id: key("Approval")?,
        name: None,
    };
    let changed = p.clone().with_roots(vec![wrong], after.to_vec());
    assert!(matches!(write_bpmn(&changed), Err(Failure::Edit(_))));
    Ok(())
}

#[test]
fn sibling_lanes_show_declared_members_and_keep_original_bounds() -> Result<(), Failure> {
    let xml = sample_file("fixtures/sibling-lanes.bpmn")?;
    let (p, access) = super::inspect(xml.as_bytes())?;
    assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
    let parent = p.lane_parent().ok_or(Failure::InvalidId)?;
    assert_eq!(parent.review_header(p.lanes()), Some(70.));
    assert_eq!(p.lane_refs(parent.lane.id()), [key("Fix")?, key("Check")?]);
    assert_eq!(p.lanes()[1].bounds().origin().y(), 190.);
    assert_eq!(p.lanes()[2].bounds().origin().y(), 359.);
    let rows: Vec<_> = p
        .nodes()
        .iter()
        .filter_map(|n| p.lane_of(n))
        .map(|l| l.name())
        .collect();
    assert_eq!(rows, ["早番", "遅番", "完了確認"]);
    assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    Ok(())
}

#[test]
fn sibling_lanes_protect_ambiguous_positions_and_wrong_assignments() -> Result<(), Failure> {
    let xml = sample_file("fixtures/sibling-lanes.bpmn")?;
    for (from, to) in [
        (r#"y="235" width="150""#, r#"y="148.5" width="150""#),
        (r#"height="171""#, r#"height="172""#),
        (r#"width="550" height="171""#, r#"width="548" height="171""#),
        (">Fix</bpmn:flowNodeRef>", ">Done</bpmn:flowNodeRef>"),
        (r#"height="340""#, r#"height="341""#),
    ] {
        let changed = xml.replacen(from, to, 1);
        assert_ne!(changed, xml);
        let (p, _) = super::inspect(changed.as_bytes())?;
        assert!(p.lanes().is_empty(), "{from}");
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn vertical_children_keep_parent_members_separate_from_siblings() -> Result<(), Failure> {
    let xml = sample_file("fixtures/vertical-children.bpmn")?;
    let (p, access) = super::inspect(xml.as_bytes())?;
    assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
    let parent = p.lane_parent().ok_or(Failure::InvalidId)?;
    assert_eq!(parent.review_header(p.lanes()), Some(30.));
    assert_eq!(p.lane_refs(parent.lane.id()), [key("Fix")?, key("Check")?]);
    let rows: Vec<_> = p
        .nodes()
        .iter()
        .filter_map(|n| p.lane_of(n))
        .map(|l| (l.id().as_str(), l.review_child()))
        .collect();
    assert_eq!(
        rows,
        [("Early", true), ("Late", true), ("Finishers", false)]
    );
    assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    Ok(())
}

#[test]
fn vertical_children_omit_parent_refs_without_inventing_them() -> Result<(), Failure> {
    let xml = sample_file("fixtures/vertical-children.bpmn")?
        .replacen("<bpmn:flowNodeRef>Fix</bpmn:flowNodeRef>", "", 1)
        .replacen("<bpmn:flowNodeRef>Check</bpmn:flowNodeRef>", "", 1);
    let (p, _) = super::inspect(xml.as_bytes())?;
    assert_eq!(p.lanes().len(), 3);
    assert!(p.lane_refs(&key("Workers")?).is_empty());
    assert_eq!(p.lane_refs(&key("Late")?), [key("Fix")?]);
    assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    Ok(())
}

#[test]
fn vertical_children_protect_mismatched_parent_and_invalid_bounds() -> Result<(), Failure> {
    let xml = sample_file("fixtures/vertical-children.bpmn")?;
    for (from, to) in [
        (">Fix</bpmn:flowNodeRef>", ">Done</bpmn:flowNodeRef>"),
        (">Fix</bpmn:flowNodeRef>", ">Check</bpmn:flowNodeRef>"),
        ("<bpmn:flowNodeRef>Fix</bpmn:flowNodeRef>", ""),
        (r#"width="420" height="260""#, r#"width="421" height="260""#),
        (r#"width="210" height="230""#, r#"width="206" height="230""#),
        (
            r#"y="80" width="210" height="230""#,
            r#"y="81" width="210" height="229""#,
        ),
        (
            r#"bpmnElement="Workers" isHorizontal="false""#,
            r#"bpmnElement="Workers" isHorizontal="true""#,
        ),
    ] {
        let changed = xml.replacen(from, to, 1);
        assert_ne!(changed, xml);
        let (p, _) = super::inspect(changed.as_bytes())?;
        assert!(p.lanes().is_empty(), "{from}");
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn vertical_lanes_span_distinct_processes() -> Result<(), Failure> {
    let xml = sample_file("fixtures/vertical-lanes.bpmn")?;
    let (p, access) = super::inspect(xml.as_bytes())?;
    assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
    assert!(p.vertical_lanes());
    assert_eq!(p.lane_scope(), None);
    let names: Vec<_> = p.declared_lanes().map(|l| l.name()).collect();
    assert_eq!(names, ["窓口", "完了確認", "作業担当"]);
    let rows: Vec<_> = p
        .nodes()
        .iter()
        .filter_map(|n| p.lane_of(n).map(|l| (n.id().as_str(), l.name())))
        .collect();
    assert_eq!(
        rows,
        [
            ("Start", "窓口"),
            ("Send", "窓口"),
            ("Check", "作業担当"),
            ("Done", "完了確認")
        ]
    );
    assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    Ok(())
}

#[test]
fn vertical_lanes_protect_single_pool_and_keep_orientation() -> Result<(), Failure> {
    let xml = sample_file("fixtures/office.bpmn")?
        .replace(r#"isHorizontal="true""#, r#"isHorizontal="0""#);
    let (p, access) = super::inspect(xml.as_bytes())?;
    assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
    assert!(p.vertical_lanes());
    assert_eq!(p.lane_refs(&key("Row")?), [key("Check")?]);
    assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    Ok(())
}

#[test]
fn vertical_lanes_reject_inconsistent_columns() -> Result<(), Failure> {
    let xml = sample_file("fixtures/vertical-lanes.bpmn")?;
    for input in [
        xml.replace(">Done</bpmn:flowNodeRef>", ">Check</bpmn:flowNodeRef>"),
        xml.replace(">Done</bpmn:flowNodeRef>", ">Start</bpmn:flowNodeRef>"),
        xml.replace(r#"x="460" y="300""#, r#"x="450" y="300""#),
        xml.replace(
            r#"bpmnElement="Finishers" isHorizontal="false""#,
            r#"bpmnElement="Finishers" isHorizontal="true""#,
        ),
    ] {
        assert_ne!(input, xml);
        let (p, _) = super::inspect(input.as_bytes())?;
        assert!(p.lanes().is_empty());
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn lane_scope_excludes_overlapping_called_process() -> Result<(), Failure> {
    let input = sample_file("fixtures/lane-scope.bpmn")?;
    let (p, access) = super::inspect(input.as_bytes())?;
    assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
    assert_eq!(p.lane_scope(), Some(&key("Main")?));
    let lane = &p.lanes()[0];
    assert_eq!(
        p.lane_refs(lane.id()),
        [key("Record")?, key("Run")?, key("Confirm")?]
    );
    for n in p.nodes().iter().filter(|n| n.kind() != NodeKind::Pool) {
        assert_eq!(p.lane_of(n).is_some(), n.process_scope() == p.lane_scope());
    }
    assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    Ok(())
}

#[test]
fn lane_scope_rejects_foreign_missing_and_duplicate_members() -> Result<(), Failure> {
    let input = sample_file("fixtures/lane-scope.bpmn")?;
    for replacement in [
        "",
        "<bpmn:flowNodeRef>Ship</bpmn:flowNodeRef>",
        "<bpmn:flowNodeRef>Record</bpmn:flowNodeRef>",
    ] {
        let xml = input.replace("<bpmn:flowNodeRef>Run</bpmn:flowNodeRef>", replacement);
        let (p, _) = super::inspect(xml.as_bytes())?;
        assert!(p.lanes().is_empty());
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn lane_scope_preserves_omitted_and_declared_boundaries() -> Result<(), Failure> {
    let input=sample_file("fixtures/lane-scope.bpmn")?
        .replace(r#"<bpmn:sequenceFlow id="Verify""#,r#"<bpmn:boundaryEvent id="Late" attachedToRef="Confirm"><bpmn:timerEventDefinition/></bpmn:boundaryEvent><bpmn:sequenceFlow id="Verify""#)
        .replace("</bpmndi:BPMNPlane>",r#"<bpmndi:BPMNShape id="LateShape" bpmnElement="Late"><dc:Bounds x="140" y="173" width="36" height="36"/></bpmndi:BPMNShape></bpmndi:BPMNPlane>"#);
    for declared in [false, true] {
        let xml = if declared {
            input.replace(
                "</bpmn:lane>",
                "<bpmn:flowNodeRef>Late</bpmn:flowNodeRef></bpmn:lane>",
            )
        } else {
            input.clone()
        };
        let (p, _) = super::inspect(xml.as_bytes())?;
        assert_eq!(p.lanes().len(), 1);
        let ids = p.lane_refs(p.lanes()[0].id());
        assert_eq!(ids.contains(&key("Late")?), declared);
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn call_activity_kinds_and_unshown_content() -> Result<(), Failure> {
    use flow_domain::CallKind;
    let xml = sample_file("fixtures/calls.bpmn")?
        .replace(
            "<bpmn:definitions ",
            r#"<bpmn:definitions xmlns:t="urn:example:calls" "#,
        )
        .replace(
            r#"calledElement="Dispatch""#,
            r#"calledElement="t:Dispatch""#,
        );
    let (p, access) = super::inspect(xml.as_bytes())?;
    assert_eq!(
        access,
        crate::DocumentAccess::ReadOnly(crate::ImportLimit::Structure)
    );
    let calls: Vec<_> = p
        .nodes()
        .iter()
        .filter(|n| n.kind().is_call())
        .map(|n| {
            (
                n.kind(),
                n.called_element().map(ElementId::as_str),
                n.collapsed(),
            )
        })
        .collect();
    assert_eq!(
        calls,
        [
            (
                NodeKind::CallActivity(CallKind::Process),
                Some("Dispatch"),
                true
            ),
            (
                NodeKind::CallActivity(CallKind::UserTask),
                Some("Approval"),
                false
            ),
            (
                NodeKind::CallActivity(CallKind::Task),
                Some("Archive"),
                false
            )
        ]
    );
    assert_eq!((p.nodes().len(), p.flows().len()), (6, 3));
    assert_eq!(
        (p.visible_nodes().count(), p.visible_flows().count()),
        (4, 2)
    );
    assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    Ok(())
}

#[test]
fn call_activity_does_not_excuse_missing_layout() -> Result<(), Failure> {
    let text = sample_file("fixtures/calls.bpmn")?;
    for input in [
        text.replace(r#"isExpanded="false""#,r#"isExpanded="true""#),
        text.replace(r#"calledElement="Dispatch""#,r#"calledElement="Archive""#),
        text.replace("</bpmndi:BPMNPlane>",r#"<bpmndi:BPMNShape id="Partial" bpmnElement="Begin"><dc:Bounds x="0" y="0" width="32" height="32"/></bpmndi:BPMNShape></bpmndi:BPMNPlane>"#),
        text.replace("</bpmndi:BPMNPlane>",r#"<bpmndi:BPMNEdge id="Partial" bpmnElement="First"><di:waypoint x="0" y="0"/><di:waypoint x="10" y="0"/></bpmndi:BPMNEdge></bpmndi:BPMNPlane>"#),
        text.replace("</bpmn:collaboration>",r#"<bpmn:participant id="Other" processRef="Dispatch"/></bpmn:collaboration>"#),
    ] {
        assert_ne!(input,text);
        assert_eq!(super::inspect(input.as_bytes()),Err(Failure::MissingDiagram));
    }
    Ok(())
}

#[test]
fn call_activity_rejects_invalid_targets_and_flows() -> Result<(), Failure> {
    let text = sample_file("fixtures/calls.bpmn")?;
    for (a, b) in [
        (r#"calledElement="Dispatch""#, r#"calledElement="Missing""#),
        (r#"calledElement="Dispatch""#, r#"calledElement="Run""#),
        (r#"calledElement="Dispatch""#, r#"calledElement="Confirm""#),
        (r#"targetRef="Ship""#, r#"targetRef="Run""#),
        (r#"targetRef="Ship""#, r#"targetRef="Missing""#),
    ] {
        let xml = text.replace(a, b);
        assert!(
            matches!(super::inspect(xml.as_bytes()),Err(Failure::Xml(e)) if e.reason()==&XmlRejection::InvalidTarget)
        );
    }
    Ok(())
}

fn check_partner_owners(scope: &flow_domain::CollaborationScope) -> Result<(), Failure> {
    assert_eq!(scope.id().as_str(), "Work");
    assert_eq!(scope.processes().len(), 2);
    for (owner, ids) in [
        ("Requests", &["Office", "Send", "Request"][..]),
        ("Repairs", &["Site", "Check", "Finish"][..]),
        ("Work", &["Report"][..]),
    ] {
        for id in ids {
            assert_eq!(scope.owner(&key(id)?), Some(&key(owner)?));
        }
    }
    Ok(())
}

#[test]
fn process_names_compare_missing_empty_and_multiline() -> Result<(), Failure> {
    let src = sample_file("fixtures/child-lanes.bpmn")?;
    let (old, _) = super::inspect(src.as_bytes())?;
    let next = src
        .replace("<process id=", r#"<process name="" id="#)
        .replace("受付", "修理&#10;窓口");
    let (new, access) = super::inspect(next.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let saved = read_bpmn(&write_bpmn(&new)?)?;
    assert_eq!(saved, new);
    let report = comparison_report(&old, &saved)?;
    assert_eq!(report.count(flow_review::ChangeKind::Name), 2);
    assert_eq!(report.changes().count(), 2);
    let text = alloc::format!("{}", report.without_layout());
    for term in [
        "1. プロセスの名称",
        "2. 内部プールの名称",
        "旧版　名称なし",
        "新版　\"\"",
        "修理\\n窓口",
        "参加者 \"Desk\"",
        "協調図 \"Office\"",
    ] {
        assert!(text.contains(term), "{text}");
    }
    Ok(())
}

#[test]
fn process_names_do_not_assume_renamed_participant() -> Result<(), Failure> {
    let src = sample_file("fixtures/child-lanes.bpmn")?;
    let (old, _) = super::inspect(src.as_bytes())?;
    let absent = old.clone().with_participant(None);
    let (renumbered, _) = super::inspect(src.replace("Desk", "Other").as_bytes())?;
    let (new_collab, _) = super::inspect(src.replace("Office", "Branch").as_bytes())?;
    for (a, b) in [
        (&old, &renumbered),
        (&old, &new_collab),
        (&absent, &old),
        (&old, &absent),
    ] {
        let report = comparison_report(a, b)?;
        assert_eq!(report.pending_count(), 1);
        assert_eq!(report.count(flow_review::ChangeKind::Name), 0);
        assert!(alloc::format!("{report}").contains("内部プールの対応確認待ち"));
    }
    Ok(())
}

#[test]
fn execution_review_normalizes_boolean_and_retains_protection() -> Result<(), Failure> {
    let xml = sample_file("fixtures/inclusive.bpmn")?;
    let flag = r#"isExecutable="false""#;
    let read = |value: &str| super::inspect(xml.replace(flag, value).as_bytes());
    let (enabled, access) = read(r#"isExecutable="1""#)?;
    assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
    assert_eq!(write_bpmn(&enabled), Err(Failure::ReviewOnly));
    let (same, _) = read(r#"isExecutable="true""#)?;
    assert_eq!(comparison_report(&enabled, &same)?.changes().count(), 0);
    let (old, _) = read("")?;
    for value in [flag, r#"isExecutable="0""#] {
        let (p, _) = read(value)?;
        assert_eq!(comparison_report(&old, &p)?.changes().count(), 0);
    }
    let (invalid, _) = read(r#"isExecutable="unknown""#)?;
    let report = comparison_report(&invalid, &enabled)?;
    assert_eq!(report.count(flow_review::ChangeKind::Execution), 1);
    assert!(alloc::format!("{report}").contains("真偽値として解釈できない指定"));
    Ok(())
}

#[test]
fn internal_pool_orientation_round_trip_and_comparison() -> Result<(), Failure> {
    use flow_review::{ChangeKind, LayoutVisibility};
    let src = sample_file("fixtures/pool-communication.bpmn")?;
    let (old, _) = super::inspect(src.as_bytes())?;
    let oriented = src
        .replace(
            r#"bpmnElement="Desk""#,
            r#"bpmnElement="Desk" isHorizontal="true""#,
        )
        .replace(
            r#"bpmnElement="Driver""#,
            r#"bpmnElement="Driver" isHorizontal="false""#,
        );
    let (p, access) = super::inspect(oriented.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert!(
        p.pools()
            .map(FlowNode::pool_horizontal)
            .eq([Some(true), Some(false)])
    );
    let numeric = oriented.replace("true", "1").replace("false", "0");
    let (n, access) = super::inspect(numeric.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(n, p);
    let copy = read_bpmn(&write_bpmn(&n)?)?;
    assert_eq!(copy, p);
    let report = comparison_report(&old, &copy)?;
    assert_eq!(report.count(ChangeKind::Layout), 2);
    assert_eq!(report.visible_changes(LayoutVisibility::Hidden).count(), 0);
    let text = alloc::format!("{report}");
    for value in ["プール向き未指定", "プール横向き", "プール縦向き"] {
        assert!(text.contains(value));
    }
    Ok(())
}

#[test]
fn internal_pool_orientation_keeps_omission_and_protects_bad_values() -> Result<(), Failure> {
    let src = sample_file("fixtures/pool-communication.bpmn")?;
    let example = |value: &str| {
        src.replace(
            r#"bpmnElement="Desk""#,
            &alloc::format!(r#"bpmnElement="Desk" isHorizontal="{value}""#),
        )
    };
    for value in ["false", "1", " true ", "0"] {
        let (p, access) = super::inspect(example(value).as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        let saved = xml(&p)?;
        assert_eq!(saved.matches("isHorizontal=").count(), 1);
        assert_eq!(read_bpmn(saved.as_bytes())?, p);
    }
    for value in ["no", "02", "False", ""] {
        let (p, access) = super::inspect(example(value).as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert!(write_bpmn(&p).is_err());
    }
    Ok(())
}

#[test]
fn internal_pools_reopen_before_and_after_extension() -> Result<(), Failure> {
    let a = key("Pool_1")?;
    let b = key("Pool_2")?;
    let c = key("Pool_3")?;
    let pair = blank()?
        .started_communication([a.clone(), b.clone()], key("Process_2")?, key("Flow_1")?)
        .map_err(Failure::Edit)?;
    let reopened = read_bpmn(&write_bpmn(&pair)?)?;
    assert_eq!(pair, reopened);
    let node = FlowNode::placed(
        c.clone(),
        NodeKind::Pool,
        Some("配送"),
        Bounds::new(120., 440., 320., 72.)
            .map_err(DiagramRejection::from)
            .map_err(Failure::Edit)?,
    )
    .map_err(Failure::Edit)?;
    let three = reopened
        .added_internal_pool(node, key("Process_3")?)
        .map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&three)?)?, three);
    let linked = three
        .with_connection(key("Flow_2")?, &b, &c)
        .map_err(Failure::Edit)?;
    let saved = xml(&linked)?;
    assert_eq!(saved.matches("processRef=").count(), 3);
    assert_eq!(saved.matches("<bpmn:messageFlow ").count(), 2);
    assert_eq!(read_bpmn(saved.as_bytes())?, linked);
    let renamed = linked.renamed(&a, Some("販売部")).map_err(Failure::Edit)?;
    assert_eq!(comparison_report(&linked, &renamed)?.changes().count(), 1);
    Ok(())
}

#[test]
fn pool_communication_round_trip_preserves_each_process() -> Result<(), Failure> {
    let input = sample_file("fixtures/pool-communication.bpmn")?;
    let (p, access) = super::inspect(input.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert!(p.pool_communication());
    let scope = p.collaboration_scope().ok_or(Failure::MissingDiagram)?;
    assert_eq!(scope.position(), 1);
    assert!(
        scope
            .declarations()
            .map(|(id, explicit)| (id.as_str(), explicit))
            .eq([("Z", true), ("A", false)])
    );
    let flow = &p.flows()[0];
    assert!(
        p.reconnected(flow.id(), flow.source(), flow.source())
            .is_err()
    );
    let q = p
        .renamed(flow.source(), Some("受付"))
        .map_err(Failure::Edit)?
        .renamed(flow.id(), Some("依頼票"))
        .map_err(Failure::Edit)?;
    let saved = xml(&q)?;
    check_pool_process_xml(&saved);
    let copy = read_bpmn(saved.as_bytes())?;
    assert_eq!(copy, q);
    assert_eq!(comparison_report(&p, &copy)?.changes().count(), 2);
    Ok(())
}

fn check_pool_process_xml(saved: &str) {
    assert_eq!(saved.matches("<bpmn:participant ").count(), 2);
    assert_eq!(saved.matches("isExecutable=").count(), 1);
    assert!(saved.contains(r#"id="Z" name="依頼受付" isExecutable="false""#));
    assert!(saved.contains(r#"id="A" name="出荷">"#));
}

#[test]
fn pool_communication_protects_other_structures() -> Result<(), Failure> {
    let input = sample_file("fixtures/pool-communication.bpmn")?;
    for (old, new) in [
        ("false", "true"),
        ("false", "1"),
        (r#"processRef="Z""#, r#"processRef="A""#),
        (r#"targetRef="Driver""#, r#"targetRef="Desk""#),
        (r#"id="Notice""#, r#"id="Notice" extra="value""#),
        (
            r#"name="出荷"/>"#,
            r#"name="出荷"><bpmn:task id="T"/></bpmn:process>"#,
        ),
        (
            r#"name="出荷"/>"#,
            r#"name="出荷"><bpmn:extensionElements/></bpmn:process>"#,
        ),
        (
            r#"<bpmn:messageFlow id="Notice" sourceRef="Desk" targetRef="Driver"/>"#,
            "",
        ),
    ] {
        let changed = input.replace(old, new);
        assert_ne!(changed, input);
        if let Ok((p, access)) = super::inspect(changed.as_bytes()) {
            assert!(
                matches!(access, crate::DocumentAccess::ReadOnly(_)),
                "{new}"
            );
            assert!(write_bpmn(&p).is_err());
        }
    }
    Ok(())
}

#[test]
fn collaboration_declarations_keep_position_order_and_presence() -> Result<(), Failure> {
    let src = sample_file("fixtures/partners.bpmn")?;
    let (old, _) = super::inspect(src.as_bytes())?;
    let at = |s| src.find(s).ok_or(Failure::MissingDiagram);
    let first = at("<bpmn:collaboration ")?;
    let second = at("<bpmn:process ")?;
    let third = at(r#"<bpmn:process id="Repairs""#)?;
    let end = at("<bpmndi:BPMNDiagram")?;
    let c = &src[first..second];
    let req = &src[second..third];
    let rep = src[third..end].replace(r#"isExecutable="false""#, "");
    for (position, middle) in [[c, &rep, req], [&rep, c, req], [&rep, req, c]]
        .into_iter()
        .enumerate()
    {
        let xml = alloc::format!("{}{}{}", &src[..first], middle.concat(), &src[end..]);
        let (p, access) = super::inspect(xml.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        let scope = p.collaboration_scope().ok_or(Failure::MissingDiagram)?;
        assert_eq!(scope.position(), position);
        assert!(
            scope
                .declarations()
                .map(|(id, flag)| (id.as_str(), flag))
                .eq([("Repairs", false), ("Requests", true)])
        );
        assert_eq!(comparison_report(&old, &p)?.changes().count(), 0);
        assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    }
    Ok(())
}

#[test]
fn execution_review_matches_reordered_collaboration_by_process_id() -> Result<(), Failure> {
    let src = sample_file("fixtures/partners.bpmn")?;
    let (old, _) = super::inspect(src.as_bytes())?;
    let start = src.find("<bpmn:process ").ok_or(Failure::MissingDiagram)?;
    let second = src
        .find(r#"<bpmn:process id="Repairs""#)
        .ok_or(Failure::MissingDiagram)?;
    let end = src
        .find("<bpmndi:BPMNDiagram")
        .ok_or(Failure::MissingDiagram)?;
    let reordered = alloc::format!(
        "{}{}{}{}",
        &src[..start],
        &src[second..end],
        &src[start..second],
        &src[end..]
    );
    let changed = reordered.replacen(r#"isExecutable="false""#, r#"isExecutable="true""#, 1);
    let (new, _) = super::inspect(changed.as_bytes())?;
    let report = comparison_report(&old, &new)?;
    assert_eq!(report.changes().count(), 1);
    assert_eq!(report.count(flow_review::ChangeKind::Execution), 1);
    let text = alloc::format!("{}", report.without_layout());
    assert!(text.contains("実行指定") && text.contains("Repairs") && text.contains("isExecutable"));
    assert!(!text.contains("Requests"));
    assert_eq!(write_bpmn(&new), Err(Failure::ReviewOnly));
    Ok(())
}

#[test]
fn process_names_use_process_keys_not_declaration_order() -> Result<(), Failure> {
    let src = sample_file("fixtures/partners.bpmn")?;
    let (old, _) = super::inspect(src.as_bytes())?;
    let changed = src
        .replace(
            "<bpmn:process id=\"Requests\"",
            r#"<bpmn:process name="発注" id="Requests""#,
        )
        .replace(
            "<bpmn:process id=\"Repairs\"",
            r#"<bpmn:process name="現地作業" id="Repairs""#,
        );
    let (new, _) = super::inspect(changed.as_bytes())?;
    let report = comparison_report(&old, &new)?;
    assert_eq!(report.changes().count(), 2);
    assert_eq!(report.count(flow_review::ChangeKind::Name), 2);
    let text = alloc::format!("{report}");
    assert!(text.contains("現地作業") && text.contains("発注"));
    assert!(text.find("現地作業") < text.find("発注"));
    assert!(!text.contains("内部プールの名称"));
    Ok(())
}

#[test]
fn collaboration_comparison_retains_identity_and_changed_owners() -> Result<(), Failure> {
    use flow_review::ChangeKind;
    let source = sample_file("fixtures/partners.bpmn")?;
    let (old, _) = super::inspect(source.as_bytes())?;
    let revised = source
        .replace("修理を依頼", "点検を依頼")
        .replace("現場", "修理班")
        .replace(
            "<bpmn:startEvent ",
            "<bpmn:documentation>受付後に通知</bpmn:documentation><bpmn:startEvent ",
        )
        .replace(
            "<bpmn:receiveTask ",
            "<bpmn:documentation>翌日対応</bpmn:documentation><bpmn:receiveTask ",
        );
    let (new, access) = super::inspect(revised.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(read_bpmn(&write_bpmn(&new)?)?, new);
    let report = comparison_report(&old, &new)?;
    let scope = report.collaboration().ok_or(Failure::RoundTripMismatch)?;
    check_partner_owners(scope)?;
    assert_eq!(report.count(ChangeKind::Name), 2);
    assert_eq!(report.count(ChangeKind::Documentation), 2);
    assert_eq!(report.changes().count(), 4);
    let text = alloc::format!("{}", report.without_layout());
    for word in [
        "協調図 \"Work\"（2プロセス）",
        "内部プール ID \"Site\"",
        "修理を依頼",
        "点検を依頼",
        "現場",
        "修理班",
        "受付後に通知",
        "翌日対応",
    ] {
        assert!(text.contains(word), "{text}");
    }
    assert!(text.find("翌日対応") < text.find("受付後に通知"));
    Ok(())
}

#[test]
fn collaboration_comparison_rejects_different_processes_and_transfers() -> Result<(), Failure> {
    use flow_review::{Origin, ReviewRejection, ReviewSession, review_flows};
    let source = sample_file("fixtures/partners.bpmn")?;
    let (old, _) = super::inspect(source.as_bytes())?;
    let compare = |new: &Process, reason| {
        let mut session = ReviewSession::<(), ()>::empty();
        assert_eq!(
            review_flows(&session.begin(), &old, new, Origin::ConfirmedSame),
            Err(reason)
        );
    };
    compare(&documented()?, ReviewRejection::DifferentCollaboration);
    for input in [
        source.replace("Work", "Alternate"),
        source.replace("Requests", "Service"),
    ] {
        let (new, _) = super::inspect(input.as_bytes())?;
        compare(&new, ReviewRejection::DifferentCollaboration);
    }
    for input in [
        source
            .replace(r#"processRef="Requests""#, r#"processRef="Swap""#)
            .replace(r#"processRef="Repairs""#, r#"processRef="Requests""#)
            .replace("Swap", "Repairs"),
        source
            .replace("\"Send\"", "\"Swap\"")
            .replace("\"Check\"", "\"Send\"")
            .replace("\"Swap\"", "\"Check\""),
        source
            .replace("\"Request\"", "\"Swap\"")
            .replace("\"Finish\"", "\"Request\"")
            .replace("\"Swap\"", "\"Finish\""),
    ] {
        let (new, _) = super::inspect(input.as_bytes())?;
        compare(&new, ReviewRejection::DifferentOwner);
    }
    let mut session = ReviewSession::<(), ()>::empty();
    assert_eq!(
        review_flows(&session.begin(), &old, &old, Origin::Unconfirmed),
        Err(ReviewRejection::UnconfirmedOrigin)
    );
    Ok(())
}

#[test]
fn collaboration_comparison_checks_annotation_scope_and_character_reference() -> Result<(), Failure>
{
    use flow_review::{ChangeKind, Origin, ReviewRejection, ReviewSession, review_flows};
    let source = sample_file("fixtures/partners.bpmn")?
        .replace("受付","office").replace("現場","site").replace("修理を依頼","request")
        .replace("依頼を確認","confirm").replace("UTF-8","ISO-8859-1")
        .replace("</bpmndi:BPMNPlane>",r#"<bpmndi:BPMNShape id="NoteShape" bpmnElement="Note"><dc:Bounds x="80" y="40" width="90" height="20"/></bpmndi:BPMNShape></bpmndi:BPMNPlane>"#);
    let add = |here: &str, text: &str| {
        let at = alloc::format!("<bpmn:{here} ");
        source.replace(&at,&alloc::format!(r#"<bpmn:textAnnotation id="Note"><bpmn:text>{text}</bpmn:text></bpmn:textAnnotation>{at}"#))
    };
    let (old, _) = super::inspect(add("startEvent", "Before").as_bytes())?;
    let changed = add("startEvent", "&#x65b0;");
    assert!(changed.is_ascii());
    let (new, _) = super::inspect(changed.as_bytes())?;
    let report = comparison_report(&old, &new)?;
    assert_eq!(report.count(ChangeKind::Annotation), 1);
    assert!(alloc::format!("{report}").contains("注釈　\"新\""));
    let (other, _) = super::inspect(add("receiveTask", "Before").as_bytes())?;
    let mut session = ReviewSession::<(), ()>::empty();
    assert_eq!(
        review_flows(&session.begin(), &old, &other, Origin::ConfirmedSame),
        Err(ReviewRejection::DifferentOwner)
    );
    Ok(())
}

#[test]
fn collaboration_partner_rename_preserves_scopes_and_protects_source() -> Result<(), Failure> {
    let input = sample_file("fixtures/partners.bpmn")?;
    let (p, access) = super::inspect(input.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    check_partners(&p);
    assert!(p.names_only());
    assert!(read_bpmn(input.as_bytes()).is_err());
    let q = p
        .renamed(&key("Send")?, Some("点検を依頼"))
        .map_err(Failure::Edit)?
        .renamed(&key("Report")?, Some("点検票"))
        .map_err(Failure::Edit)?;
    let copy = read_bpmn(&write_bpmn(&q)?)?;
    check_partners(&copy);
    assert_eq!(copy, q);
    assert_eq!(
        comparison_report(&p, &copy)?.count(flow_review::ChangeKind::Name),
        2
    );
    Ok(())
}

#[test]
fn collaboration_partner_unknown_and_execution_are_protected() -> Result<(), Failure> {
    let input = sample_file("fixtures/partners.bpmn")?;
    for sample in [
        input.replace("false", "true"),
        input.replace(r#"id="Send""#, r#"id="Send" extra="x""#),
        input.replace("<bpmn:startEvent ", "<bpmn:eventBasedGateway "),
        input.replace("<bpmn:startEvent ", "<bpmn:subProcess "),
    ] {
        assert_ne!(sample, input);
        if let Ok((p, access)) = super::inspect(sample.as_bytes()) {
            assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
            assert!(p.is_review_only());
            assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
        }
    }
    Ok(())
}

fn check_partners(p: &Process) {
    assert_eq!((p.id(), p.local_pool()), (None, None));
    assert_eq!(p.pools().count(), 2);
    assert_eq!(p.pools().filter(|n| n.internal_pool()).count(), 2);
    let scopes: Vec<_> = p
        .nodes()
        .iter()
        .filter_map(|n| n.process_scope().map(ElementId::as_str))
        .collect();
    assert_eq!(
        scopes,
        [
            "Requests", "Repairs", "Requests", "Requests", "Repairs", "Repairs"
        ]
    );
    assert_eq!(p.flows().len(), 3);
    assert_eq!(p.flows().iter().filter(|f| f.is_message()).count(), 1);
    assert!(p.flows()[2].is_message());
}

#[test]
fn collaboration_review_rejects_invalid_ownership() -> Result<(), Failure> {
    let input = sample_file("fixtures/partners.bpmn")?;
    for (from, to, reason) in [
        (
            r#"targetRef="Send""#,
            r#"targetRef="Check""#,
            XmlRejection::InvalidTarget,
        ),
        (
            r#"sourceRef="Start""#,
            r#"sourceRef="Check""#,
            XmlRejection::InvalidSource,
        ),
        (
            r#"targetRef="Check""#,
            r#"targetRef="Office""#,
            XmlRejection::InvalidTarget,
        ),
        (
            r#"processRef="Repairs""#,
            r#"processRef="Unknown""#,
            XmlRejection::InvalidTarget,
        ),
        (
            r#"processRef="Requests""#,
            r#"processRef="Repairs""#,
            XmlRejection::InvalidTarget,
        ),
        (
            r#"bpmnElement="Work""#,
            r#"bpmnElement="Requests""#,
            XmlRejection::ProcessCount,
        ),
        (
            r#"id="Repairs""#,
            r#"id="Requests""#,
            XmlRejection::DuplicateId,
        ),
        (
            "</bpmndi:BPMNDiagram>",
            r#"<bpmndi:BPMNPlane bpmnElement="Work"/></bpmndi:BPMNDiagram>"#,
            XmlRejection::ProcessCount,
        ),
        (
            "<bpmn:endEvent ",
            r#"<bpmn:boundaryEvent id="Extra" attachedToRef="Send"/><bpmn:endEvent "#,
            XmlRejection::InvalidTarget,
        ),
    ] {
        let changed = input.replacen(from, to, 1);
        assert_ne!(input, changed);
        assert!(
            matches!(super::inspect(changed.as_bytes()),Err(Failure::Xml(e)) if e.reason()==&reason),
            "{from}"
        );
    }
    Ok(())
}

#[test]
fn unsupported_external_details_only_allow_inspection() -> Result<(), Failure> {
    use crate::{DocumentAccess, ImportLimit as L};
    let text = xml(&purchase()?)?;
    for (from, to, reason) in [
        ("<bpmn:task ", "<bpmn:task custom=\"yes\" ", L::Attribute),
        ("<bpmn:task ", "<!--重要--><bpmn:task ", L::Annotation),
        (
            "<bpmn:task ",
            "<bpmn:extensionElements><x xmlns=\"urn:vendor\"/></bpmn:extensionElements><bpmn:task ",
            L::Extension,
        ),
        (
            "<bpmn:task ",
            "<bpmn:complexGateway id=\"other\"/><bpmn:task ",
            L::Structure,
        ),
        ("<dc:Bounds ", "<dc:Bounds rotation=\"30\" ", L::Attribute),
        (
            "</bpmndi:BPMNShape>",
            "<bpmndi:BPMNLabel extra=\"true\"/></bpmndi:BPMNShape>",
            L::Attribute,
        ),
        ("FlowDI_Plane", "FlowDI_Diagram", L::Diagram),
        (
            "bpmnElement=\"購買申請\"",
            "bpmnElement=\"other\"",
            L::Diagram,
        ),
        (
            "isExecutable=\"false\"",
            "isExecutable=\"true\"",
            L::Attribute,
        ),
        ("urn:neneflow:bpmn:1", "urn:neneflow:bpmn:2", L::Version),
        ("bpmn:tFormalExpression", "bpmn:tExpression", L::Attribute),
    ] {
        let changed = text.replacen(from, to, 1);
        assert_ne!(changed, text);
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert_eq!(access, DocumentAccess::ReadOnly(reason), "{from}");
        assert!(p.is_review_only());
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn external_inspection_accepts_prefix_and_numeric_spelling_but_not_broken_inputs()
-> Result<(), Failure> {
    use crate::DocumentAccess;
    let p = purchase()?;
    let xml = xml(&p)?
        .replace("xmlns:bpmn=", "xmlns:m=")
        .replace("bpmn:", "m:")
        .replace("urn:neneflow:m:1", "urn:external")
        .replace("x=\"-1.25\"", "x=\"-1.250\"");
    assert_eq!(super::inspect(xml.as_bytes())?, (p, DocumentAccess::Import));
    for (name, replacement, reason) in [
        ("id=\"承認\"", "id=\"申請\"", XmlRejection::DuplicateId),
        (
            "targetRef=\"承認\"",
            "targetRef=\"other\"",
            XmlRejection::InvalidTarget,
        ),
    ] {
        let altered = xml.replacen(name, replacement, 1);
        assert!(
            matches!(super::inspect(altered.as_bytes()),Err(Failure::Xml(e)) if e.reason()==&reason)
        );
    }
    let multi = xml.replace("</m:process>", "</m:process><m:process id=\"extra\"/>");
    assert!(
        matches!(super::inspect(multi.as_bytes()),Err(Failure::Xml(e)) if *e.reason()==XmlRejection::ProcessCount)
    );
    let head = xml
        .split("<bpmndi:BPMNDiagram")
        .next()
        .ok_or(Failure::InvalidText)?;
    let no_diagram = alloc::format!("{head}</m:definitions>");
    assert_eq!(
        super::inspect(no_diagram.as_bytes()),
        Err(Failure::MissingDiagram)
    );
    Ok(())
}

fn key(text: &str) -> Result<ElementId, Failure> {
    ElementId::parse(text).map_err(|_| Failure::InvalidId)
}
fn blank() -> Result<Process, Failure> {
    Ok(Process::new(Some(key("Process_1")?), None, Vec::new()))
}

fn purchase() -> Result<Process, Failure> {
    let mut nodes = Vec::new();
    for (name, kind, title, x, y) in [
        ("開始", NodeKind::Start, None, -1.25, 36.),
        (
            "申請",
            NodeKind::Task,
            Some("購入 📎 \"文具\" & <備品>\r\n\t'見積'"),
            60.125,
            16.,
        ),
        ("判定", NodeKind::Exclusive, Some(""), 226., 24.),
        ("承認", NodeKind::Task, Some("部長承認"), 355., -90.),
        ("終了", NodeKind::End, None, 512., 36.),
    ] {
        let b = kind
            .initial_bounds(x, y)
            .map_err(|_| Failure::MissingDiagram)?;
        nodes.push(FlowNode::placed(key(name)?, kind, title, b).map_err(Failure::Edit)?);
    }
    let mut p =
        Process::new(Some(key("購買申請")?), Some("urn:標準".into()), Vec::new()).with_nodes(nodes);
    for (name, from, to) in [
        ("A", "開始", "申請"),
        ("B", "申請", "判定"),
        ("C", "判定", "承認"),
        ("D", "判定", "終了"),
        ("E", "承認", "終了"),
    ] {
        p = p
            .with_connection(key(name)?, &key(from)?, &key(to)?)
            .map_err(Failure::Edit)?;
    }
    let (c, d, g) = (key("C")?, key("D")?, key("判定")?);
    let bend = Waypoint::new(258.1234567890123, -52.).map_err(|_| Failure::MissingDiagram)?;
    let expr = Expression::new(
        "  金額 >= 500000 && a < b ]]> \r\n\t".into(),
        Some("urn:式?a=1&b=2".into()),
    );
    p.with_condition(&c, Some(expr))
        .and_then(|p| p.with_default_flow(&g, Some(&d)))
        .and_then(|p| p.with_outgoing(&g, &[d, c.clone()]))
        .and_then(|p| p.with_bends(&c, &[bend]))
        .and_then(|p| p.renamed(&c, Some("要承認 & 確認")))
        .map_err(Failure::Edit)
}
fn xml(p: &Process) -> Result<String, Failure> {
    String::from_utf8(write_bpmn(p)?).map_err(|_| Failure::InvalidText)
}

#[test]
fn purchase_round_trips_document_and_explicit_orders_separately() -> Result<(), Failure> {
    let p = purchase()?;
    let text = xml(&p)?;
    assert!(
        text.contains("<bpmn:outgoing>D</bpmn:outgoing>\n      <bpmn:outgoing>C</bpmn:outgoing>")
    );
    assert!(text.contains("default=\"D\""));
    assert!(text.contains("xsi:type=\"bpmn:tFormalExpression\""));
    assert!(text.contains("name=\"要承認 &amp; 確認\""));
    assert!(text.contains("x=\"258.1234567890123\" y=\"-52\""));
    let loaded = read_bpmn(text.as_bytes())?;
    assert_eq!(loaded, p);
    assert_eq!(xml(&loaded)?, text);
    Ok(())
}

#[test]
fn blank_disconnected_and_empty_values_remain_distinct() -> Result<(), Failure> {
    let p = blank()?;
    assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    let one = p.with_nodes(vec![
        FlowNode::new(key("X")?, NodeKind::Task, Some("確認".into()))
            .with_bounds(Bounds::new(1., 2., 143.5, 71.25).map_err(|_| Failure::MissingDiagram)?),
    ]);
    assert_eq!(read_bpmn(&write_bpmn(&one)?)?, one);
    let p = purchase()?
        .with_condition(
            &key("C")?,
            Some(Expression::new(String::new(), Some(String::new()))),
        )
        .map_err(Failure::Edit)?;
    let loaded = read_bpmn(&write_bpmn(&p)?)?;
    assert_eq!(loaded, p);
    assert_eq!(loaded.flows()[2].condition(), Condition::Expression(""));
    assert_eq!(loaded.flows()[3].condition(), Condition::Absent);
    Ok(())
}

#[test]
fn unsupported_input_cannot_be_resaved_through_review() -> Result<(), Failure> {
    let text = xml(&purchase()?)?;
    for (from, to) in [
        ("urn:neneflow:bpmn:1", "urn:neneflow:bpmn:2"),
        ("<bpmn:task ", "<bpmn:task custom=\"1\" "),
        ("<bpmn:process ", "<!--注記--><bpmn:process "),
        (
            "<bpmn:definitions ",
            "<bpmn:definitions xmlns:x=\"urn:other\" ",
        ),
        ("<dc:Bounds ", "<dc:Bounds rotation=\"90\" "),
        (
            "</bpmn:process>",
            "<bpmn:extensionElements><x xmlns=\"urn:extra\"/></bpmn:extensionElements></bpmn:process>",
        ),
        ("bpmnElement=\"購買申請\"", "bpmnElement=\"missing\""),
        ("bpmn:tFormalExpression", "bpmn:tExpression"),
    ] {
        let altered = text.replacen(from, to, 1);
        assert_ne!(altered, text);
        assert_eq!(
            read_bpmn(altered.as_bytes()),
            Err(Failure::UnsupportedFormat)
        );
        let projected = super::parse(altered.as_bytes())?;
        let pair = crate::ParsedPair::from_processes(projected.clone(), projected);
        let renamed = pair
            .old_process()
            .renamed(&key("申請")?, Some("改名"))
            .map_err(Failure::Edit)?;
        assert_eq!(write_bpmn(&renamed), Err(Failure::ReviewOnly));
    }
    Ok(())
}

const RELATED: &str = r#"<bpmndi:BPMNEdge id="wire" bpmnElement="link"><di:waypoint x="3" y="5"/><di:waypoint x="4" y="6"/></bpmndi:BPMNEdge>"#;

fn association_sample() -> Result<String, Failure> {
    Ok(sample_file("fixtures/manual-shipping.bpmn")?
        .replace("</bpmn:process>",r#"<bpmn:association id="link" sourceRef="Task_3" targetRef="note"/><bpmn:textAnnotation id="note"><bpmn:text>添付</bpmn:text></bpmn:textAnnotation></bpmn:process>"#)
        .replace("</bpmndi:BPMNPlane>",&alloc::format!("{RELATED}</bpmndi:BPMNPlane>")))
}

#[test]
fn group_values_shared_forward_refs_and_shape_order_survive_edit() -> Result<(), Failure> {
    let text = sample_file("fixtures/grouped-shipping.bpmn")?
        .replace(
            "<bpmn:definitions ",
            r#"<bpmn:definitions xmlns:local="urn:example:shipping" "#,
        )
        .replace(
            r#"id="Group_2"/>"#,
            r#"id="Group_2" categoryValueRef="local:Value_1"/>"#,
        );
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p.category_value(&key("Value_1")?), Some("書類 & 記録"));
    assert_eq!(p.categories().next().map(|c| c.values.len()), Some(2));
    assert_eq!((p.nodes().len(), p.flows().len()), (7, 7));
    assert!(p.document_ids().any(|id| id.as_str() == "Value_2"));
    let edited = p.removed(&key("Task_3")?).map_err(Failure::Edit)?;
    let saved = xml(&edited)?;
    assert_eq!(saved.matches(r#"categoryValueRef="Value_1""#).count(), 2);
    assert_eq!(
        edited.plane().last().map(|s| s.id().as_str()),
        Some("Group_2")
    );
    assert_eq!(read_bpmn(saved.as_bytes())?, edited);
    Ok(())
}

#[test]
fn group_missing_values_and_unsupported_attributes_are_protected() -> Result<(), Failure> {
    let text = sample_file("fixtures/grouped-shipping.bpmn")?;
    for (from, to) in [
        (
            r#"categoryValueRef="Value_1""#,
            r#"categoryValueRef="Cat_1""#,
        ),
        (
            r#"categoryValueRef="Value_1""#,
            r#"categoryValueRef="Unknown""#,
        ),
        (
            r#"categoryValueRef="Value_1""#,
            r#"categoryValueRef="Task_1""#,
        ),
        ("<bpmn:group ", r#"<bpmn:group name="分類" "#),
        (
            "<bpmn:categoryValue ",
            r#"<bpmn:categoryValue custom="extra" "#,
        ),
        (r#"bpmnElement="Group_2""#, r#"bpmnElement="Cat_1""#),
    ] {
        let input = text.replace(from, to);
        assert_ne!(input, text);
        let (p, access) = super::inspect(input.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn group_subprocess_expansion_omitted_until_toggled() -> Result<(), Failure> {
    let sample = sample_file("fixtures/subprocess.bpmn")?;
    let canonical = sample
        .replace("\r\n", "\n")
        .replace(r#" isExpanded="true""#, "");
    assert_eq!(
        super::inspect(canonical.as_bytes())?.1,
        crate::DocumentAccess::Native
    );
    let bare = canonical.replace("urn:neneflow:bpmn:1", "urn:example:outside");
    let (p, access) = super::inspect(bare.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p.visible_nodes().count(), 3);
    assert!(!xml(&p)?.contains("isExpanded"));
    let sub = key("SubProcess_1")?;
    let opened = p.toggled(&sub).map_err(Failure::Edit)?;
    assert!(xml(&opened)?.contains(r#"isExpanded="true""#));
    let closed = opened.toggled(&sub).map_err(Failure::Edit)?;
    assert!(xml(&closed)?.contains(r#"isExpanded="false""#));
    Ok(())
}

#[test]
fn data_references_keep_declarations_and_labels_through_edit() -> Result<(), Failure> {
    let input = sample_file("fixtures/data-shipping.bpmn")?;
    let (p, access) = super::inspect(input.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!((p.nodes().len(), p.flows().len()), (7, 7));
    assert_eq!((p.data().len(), p.data_shapes().count()), (3, 2));
    assert_eq!(p.comparison_limits().unsupported_model(), 2);
    assert_eq!(p.comparison_limits().unsupported_diagram(), 2);
    assert!(
        p.model()
            .iter()
            .skip(6)
            .take(4)
            .map(|i| i.id().as_str())
            .eq(["Ref_1", "End_1", "Doc_1", "Archive_1"])
    );
    assert!(
        p.plane()
            .skip(14)
            .take(2)
            .map(|i| i.id().as_str())
            .eq(["Archive_1", "Ref_1"])
    );
    let edited = p
        .renamed(p.nodes()[5].id(), Some("照合 & 封入"))
        .map_err(Failure::Edit)?;
    let saved = xml(&edited)?;
    let reloaded = read_bpmn(saved.as_bytes())?;
    assert_eq!(reloaded.data(), p.data());
    assert_eq!(reloaded, edited);
    Ok(())
}

#[test]
fn data_store_only_import_requires_matching_empty_plane() -> Result<(), Failure> {
    let p = blank()?.with_roots(
        vec![],
        vec![flow_domain::RootDefinition::Store {
            attributes: flow_domain::StoreAttributes::EMPTY,
            id: key("Store")?,
            name: Some("受付".into()),
        }],
    );
    let native = write_bpmn(&p)?;
    let xml = core::str::from_utf8(&native).map_err(|_| Failure::InvalidText)?;
    let short = xml.replace(">\n    </bpmndi:BPMNPlane>", " />");
    assert_ne!(short, xml);
    assert_eq!(
        super::inspect(short.as_bytes())?,
        (p, crate::DocumentAccess::Import)
    );
    let head = xml
        .split("<bpmndi:BPMNDiagram")
        .next()
        .ok_or(Failure::InvalidText)?;
    let missing = alloc::format!("{head}</bpmn:definitions>");
    assert_eq!(
        super::inspect(missing.as_bytes()),
        Err(Failure::MissingDiagram)
    );
    for invalid in [
        short.replace("bpmnElement=\"Process_1\"", "bpmnElement=\"Store\""),
        short.replace("name=\"受付\"", "name=\"受付\" unknown=\"1\""),
        short.replace("<bpmndi:BPMNPlane", "<!--lost--><bpmndi:BPMNPlane"),
    ] {
        assert_ne!(invalid, short);
        assert!(super::inspect(invalid.as_bytes()).is_err());
    }
    Ok(())
}

#[test]
fn data_store_attributes_round_trip_and_reserve_state_id() -> Result<(), Failure> {
    let src = sample_file("fixtures/store-refs.bpmn")?.replace(
        r#"name="配送データベース"/>"#,
        concat!(
            r#"name="配送データベース" isUnlimited=" 0 " capacity="+000184467440737095516160">"#,
            r#"<bpmn:dataState name="保存中" id="State"/></bpmn:dataStore>"#
        ),
    );
    let (p, access) = super::inspect(src.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert!(p.document_ids().any(|k| k.as_str() == "State"));
    let saved = xml(&p)?;
    assert!(saved.contains(r#"capacity="184467440737095516160" isUnlimited="false""#));
    assert!(saved.contains(r#"<bpmn:dataState id="State" name="保存中"/>"#));
    assert_eq!(read_bpmn(saved.as_bytes())?, p);
    let dup = src.replace(r#"id="State""#, r#"id="Archive_1""#);
    assert!(super::inspect(dup.as_bytes()).is_err());
    Ok(())
}

#[test]
fn data_store_attributes_separate_before_after_and_reject_misplaced_state() -> Result<(), Failure> {
    let text=sample_file("fixtures/store-refs.bpmn")?.replace(
        "<bpmn:process ",
        r#"<bpmn:dataStore id="Earlier"><bpmn:dataState name="前"/></bpmn:dataStore><bpmn:process "#,
    );
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let saved = xml(&p)?;
    assert_eq!(saved.matches("bpmn:dataState").count(), 1);
    assert!(saved.contains("name=\"前\"/>\n  </bpmn:dataStore>"));
    for invalid in [
        text.replace("name=\"前\"", "unknown=\"前\""),
        text.replace("</bpmn:process>", "<bpmn:dataState/></bpmn:process>"),
        text.replace("</bpmn:dataStore>", "</bpmn:dataStore><bpmn:dataState/>"),
        text.replace(
            "<bpmn:dataState name=\"前\"/>",
            "<bpmn:dataState>lost</bpmn:dataState>",
        ),
    ] {
        let (protected, access) = super::inspect(invalid.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&protected), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn data_store_attributes_have_separate_definition_changes() -> Result<(), Failure> {
    let src = sample_file("fixtures/store-refs.bpmn")?;
    let (old, _) = super::inspect(src.as_bytes())?;
    for (suffix, expected) in [
        (r#" capacity="3"/>"#, "容量 3"),
        (r#" isUnlimited="1"/>"#, "無制限 はい"),
        (r#" isUnlimited="false"/>"#, "無制限 いいえ"),
        ("><bpmn:dataState/></bpmn:dataStore>", "状態 "),
        (r#"><bpmn:dataState name="有効"/></bpmn:dataStore>"#, "有効"),
    ] {
        let src = src.replace(
            r#"name="配送データベース"/>"#,
            &alloc::format!("name=\"配送データベース\"{suffix}"),
        );
        let (new, access) = super::inspect(src.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        assert_eq!(read_bpmn(&write_bpmn(&new)?)?, new);
        assert_eq!(new.data(), old.data());
        let report = comparison_report(&old, &new)?;
        assert_eq!(report.count(flow_review::ChangeKind::Definition), 1);
        assert_eq!(report.changes().count(), 1);
        assert!(alloc::format!("{}", report.without_layout()).contains(expected));
    }
    Ok(())
}

#[test]
fn data_store_refs_forward_and_separate_names() -> Result<(), Failure> {
    let text = sample_file("fixtures/store-refs.bpmn")?;
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p.store_ids().next().map(ElementId::as_str), Some("Archive"));
    assert!(p.document_ids().any(|id| id.as_str() == "Archive"));
    let edited = p
        .renamed(p.nodes()[5].id(), Some("封入"))
        .map_err(Failure::Edit)?;
    let saved = xml(&edited)?;
    assert!(saved.contains(r#"dataStore id="Archive" name="配送データベース""#));
    assert!(saved.contains(r#"name="配送記録" dataStoreRef="Archive""#));
    assert_eq!(read_bpmn(saved.as_bytes())?, edited);
    Ok(())
}

#[test]
fn data_store_refs_share_preceding_unnamed_store() -> Result<(), Failure> {
    let text = sample_file("fixtures/data-shipping.bpmn")?
        .replace(
            "<bpmn:definitions ",
            r#"<bpmn:definitions xmlns:local="urn:example:shipping" "#,
        )
        .replace(
            "<bpmn:process ",
            r#"<bpmn:dataStore id="S"/><bpmn:process "#,
        )
        .replace(
            "<bpmn:dataStoreReference ",
            r#"<bpmn:dataStoreReference dataStoreRef="local:S" "#,
        )
        .replace("dataObjectReference", "dataStoreReference")
        .replace(r#"dataObjectRef="Doc_1""#, r#"dataStoreRef="S""#);
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let saved = xml(&p)?;
    assert_eq!(saved.matches(r#"dataStoreRef="S""#).count(), 2);
    assert!(saved.contains(r#"<bpmn:dataStore id="S"/>"#));
    assert_eq!(read_bpmn(saved.as_bytes())?, p);
    Ok(())
}

#[test]
fn data_store_refs_protect_wrong_targets_and_attributes() -> Result<(), Failure> {
    let text = sample_file("fixtures/store-refs.bpmn")?.replace(
        "<bpmn:definitions ",
        r#"<bpmn:definitions xmlns:foreign="urn:foreign" "#,
    );
    for changed in [
        text.replace(r#"dataStoreRef="Archive""#, r#"dataStoreRef="Doc_1""#),
        text.replace(
            r#"dataStoreRef="Archive""#,
            r#"dataStoreRef="foreign:Archive""#,
        ),
        text.replace(r#"dataStoreRef="Archive""#, r#"dataStoreRef="Task_1""#),
        text.replace(r#"dataObjectRef="Doc_1""#, r#"dataObjectRef="Archive""#),
        text.replace("<bpmn:dataStore ", r#"<bpmn:dataStore capacity="3.5" "#),
        text.replace("<bpmn:dataStore ", r#"<bpmn:dataStore isUnlimited="yes" "#),
        text.replace("<bpmn:dataStore ", r#"<bpmn:dataStore itemSubjectRef="Task_1" "#),
        text.replace(
            r#"name="配送データベース"/>"#,
            r#"name="配送データベース"><bpmn:dataState id="State"/><bpmn:dataState/></bpmn:dataStore>"#,
        ),
    ] {
        assert_ne!(changed, text);
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    let duplicate = text.replace(r#"id="Archive""#, r#"id="Task_1""#);
    assert!(super::inspect(duplicate.as_bytes()).is_err());
    Ok(())
}

#[test]
fn data_references_share_one_definition_and_protect_sequence_endpoints() -> Result<(), Failure> {
    let text = sample_file("fixtures/data-shipping.bpmn")?
        .replace(
            "<bpmn:dataStoreReference ",
            r#"<bpmn:dataObjectReference dataObjectRef="Doc_1" "#,
        )
        .replace("<bpmn:dataObject ", r#"<bpmn:dataObject isCollection="0" "#);
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let saved = xml(&p)?;
    assert_eq!(saved.matches(r#"dataObjectRef="Doc_1""#).count(), 2);
    assert!(saved.contains(r#"isCollection="false""#));
    let invalid = text.replace(r#"targetRef="End_1""#, r#"targetRef="Ref_1""#);
    assert!(
        matches!(super::inspect(invalid.as_bytes()),Err(Failure::Xml(error)) if error.reason() == &XmlRejection::InvalidTarget)
    );
    Ok(())
}

#[test]
fn data_collection_xml_boolean_round_trip() -> Result<(), Failure> {
    let text = sample_file("fixtures/data-shipping.bpmn")?;
    let target = flow_domain::DataTarget::Object(key("Doc_1")?);
    for spelling in ["1", "true", " true ", "0", "false"] {
        let xml = text.replace(
            "<bpmn:dataObject ",
            &alloc::format!(r#"<bpmn:dataObject isCollection="{spelling}" "#),
        );
        let (p, access) = super::inspect(xml.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        assert_eq!(
            p.references_collection(&target),
            matches!(spelling, "1" | "true" | " true ")
        );
        let saved = write_bpmn(&p)?;
        assert_eq!(p, read_bpmn(&saved)?);
    }
    Ok(())
}

#[test]
fn data_collection_shares_one_definition_across_references() -> Result<(), Failure> {
    let text = sample_file("fixtures/data-shipping.bpmn")?.replace(
        "<bpmn:dataStoreReference ",
        r#"<bpmn:dataObjectReference dataObjectRef="Doc_1" "#,
    );
    let (single, _) = super::inspect(text.as_bytes())?;
    let target = flow_domain::DataTarget::Object(key("Doc_1")?);
    assert!(!single.references_collection(&target));
    let xml = text.replace(
        "<bpmn:dataObject ",
        r#"<bpmn:dataObject isCollection="true" "#,
    );
    let (p, _) = super::inspect(xml.as_bytes())?;
    assert!(p.references_collection(&target));
    assert!(!p.references_collection(&flow_domain::DataTarget::Store(Some(key("Doc_1")?))));
    assert_eq!(p.data_shapes().count(), 2);
    assert_eq!(p.data().iter().filter(|d| d.is_collection()).count(), 1);

    let report = comparison_report(&single, &p)?;
    assert_eq!(report.changes().count(), 1);
    assert_eq!(report.count(flow_review::ChangeKind::Data), 1);
    let message = alloc::format!("{}", report.without_layout());
    assert!(message.contains("単体") && message.contains("集合") && message.contains("Doc_1"));
    assert!(
        !p.with_data(single.data().to_vec())
            .references_collection(&target)
    );
    Ok(())
}

#[test]
fn data_state_is_local_to_each_owner() -> Result<(), Failure> {
    let input = sample_file("fixtures/data-links.bpmn")?
        .replace(r#"id="formData"/>"#, r#"id="formData"><bpmn:dataState id="draft" name="作成 &amp; 確認"/></bpmn:dataObject>"#)
        .replace(r#"dataObjectRef="formData"/>"#, r#"dataObjectRef="formData"><bpmn:dataState name="照合中"/></bpmn:dataObjectReference>"#)
        .replace(r#"name="申請台帳"/>"#, r#"name="申請台帳"><bpmn:dataState/></bpmn:dataStoreReference>"#);
    let (p, access) = super::inspect(input.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let renamed = p
        .renamed(&key("Task_1")?, Some("登録"))
        .map_err(Failure::Edit)?;
    let saved = read_bpmn(&write_bpmn(&renamed)?)?;
    assert_eq!(saved, renamed);
    assert_eq!(saved.data_links().len(), 2);
    let state = |id| {
        saved
            .data()
            .iter()
            .find(|d| d.id().as_str() == id)
            .and_then(flow_domain::DataItem::state)
    };
    assert_eq!(
        state("formData").and_then(|s| s.name.as_deref()),
        Some("作成 & 確認")
    );
    assert_eq!(
        state("form").and_then(|s| s.name.as_deref()),
        Some("照合中")
    );
    assert!(state("store").is_some_and(|s| s.name.is_none() && s.id.is_none()));
    check_data_state_changes(&input, &p)
}

fn check_data_state_changes(input: &str, p: &Process) -> Result<(), Failure> {
    for revised in [
        input.replace("draft", "ready"),
        input.replace("照合中", "照合済み"),
        input.replace("<bpmn:dataState/>", ""),
    ] {
        let (q, _) = super::inspect(revised.as_bytes())?;
        let report = comparison_report(p, &q)?;
        assert_eq!(report.changes().count(), 1);
        assert_eq!(report.count(flow_review::ChangeKind::Data), 1);
        assert!(alloc::format!("{}", report.without_layout()).contains("状態"));
    }
    Ok(())
}

#[test]
fn data_state_shared_object_changes_only_one_reference() -> Result<(), Failure> {
    use flow_review::{ChangeKind, LayoutVisibility};
    let sample = sample_file("fixtures/data-shipping.bpmn")?
        .replace(r#"<bpmn:dataStoreReference id="Archive_1" name="配送記録"/>"#,
            r#"<bpmn:dataObjectReference id="Archive_1" dataObjectRef="Doc_1"><bpmn:dataState name="未発送"/></bpmn:dataObjectReference>"#);
    let (p, _) = super::inspect(sample.as_bytes())?;
    assert_eq!(p.data_shapes().count(), 2);
    assert_eq!(
        p.data()
            .iter()
            .filter_map(flow_domain::DataItem::state)
            .count(),
        1
    );
    let changed = sample
        .replace("未発送", "発送中")
        .replace(r#"x="745""#, r#"x="765""#);
    let (q, access) = super::inspect(changed.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(read_bpmn(&write_bpmn(&q)?)?, q);
    let report = comparison_report(&p, &q)?;
    assert_eq!(report.count(ChangeKind::Data), 1);
    assert_eq!(report.count(ChangeKind::Layout), 1);
    assert_eq!(report.visible_changes(LayoutVisibility::Hidden).count(), 1);
    let text = alloc::format!("{}", report.without_layout());
    assert!(text.contains("未発送") && text.contains("発送中"));
    assert!(text.contains("Archive_1") && !text.contains("Ref_1"));
    Ok(())
}

#[test]
fn data_state_protects_unsupported_content_and_collisions() -> Result<(), Failure> {
    let sample = sample_file("fixtures/data-links.bpmn")?;
    let with = |content: &str| {
        sample.replace(
            r#"id="formData"/>"#,
            &alloc::format!(r#"id="formData">{content}</bpmn:dataObject>"#),
        )
    };
    for input in [
        with("<bpmn:dataState/><bpmn:dataState/>"),
        with("<bpmn:dataState><bpmn:documentation/></bpmn:dataState>"),
        with("<bpmn:dataState>状態</bpmn:dataState>"),
        with(r#"<bpmn:dataState other="x"/>"#),
        with(r#"<di:dataState/>"#),
        sample.replace("</bpmn:process>", "<bpmn:dataState/></bpmn:process>"),
        sample.replace("</bpmn:userTask>", "<bpmn:dataState/></bpmn:userTask>"),
    ] {
        let (p, access) = super::inspect(input.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    assert!(super::inspect(with(r#"<bpmn:dataState id="store"/>"#).as_bytes()).is_err());
    Ok(())
}

#[test]
fn data_references_protect_unresolved_and_unsupported_content() -> Result<(), Failure> {
    let text = sample_file("fixtures/data-shipping.bpmn")?;
    for (from, to) in [
        (r#"dataObjectRef="Doc_1""#, r#"dataObjectRef="Task_1""#),
        (r#"dataObjectRef="Doc_1""#, r#"dataObjectRef="missing""#),
        (r#"dataObjectRef="Doc_1""#, ""),
        (
            "<bpmn:dataObject ",
            r#"<bpmn:dataObject isCollection="invalid" "#,
        ),
        (
            "<bpmn:dataObject ",
            r#"<bpmn:dataObject itemSubjectRef="Unknown" "#,
        ),
        (
            "<bpmn:dataStoreReference ",
            r#"<bpmn:dataStoreReference dataStoreRef="Store_1" "#,
        ),
        (r#"bpmnElement="Ref_1""#, r#"bpmnElement="Doc_1""#),
    ] {
        let input = text.replace(from, to);
        assert_ne!(input, text);
        let (p, access) = super::inspect(input.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn data_review_reference_and_layout_are_separate() -> Result<(), Failure> {
    use flow_review::{ChangeKind, LayoutVisibility};
    let sample = sample_file("fixtures/store-refs.bpmn")?.replace(
        "<bpmn:dataStore ",
        r#"<bpmn:dataStore id="Cold" name="配送データベース"/><bpmn:dataStore "#,
    );
    let revised = sample
        .replace(r#"dataStoreRef="Archive""#, r#"dataStoreRef="Cold""#)
        .replace(r#"x="745""#, r#"x="765""#)
        .replace(r#"x="715""#, r#"x="735""#);
    let (old, _) = super::inspect(sample.as_bytes())?;
    let (new, access) = super::inspect(revised.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(new, read_bpmn(&write_bpmn(&new)?)?);
    let report = comparison_report(&old, &new)?;
    assert_eq!(report.count(ChangeKind::Data), 1);
    assert_eq!(report.count(ChangeKind::Layout), 1);
    assert_eq!(report.visible_changes(LayoutVisibility::Hidden).count(), 1);
    let full = alloc::format!("{report}");
    assert!(full.contains("図形 (765, 282)") && full.contains("ラベル (735, 338)"));
    let text = alloc::format!("{}", report.without_layout());
    assert!(text.contains("Archive_1") && text.contains(r#"参照先 "Archive""#));
    assert!(text.contains(r#"参照先 "Cold""#) && !text.contains("765"));
    Ok(())
}

#[test]
fn data_review_defaults_names_and_labels() -> Result<(), Failure> {
    use flow_review::ChangeKind;
    let sample = sample_file("fixtures/store-refs.bpmn")?;
    let (old, _) = super::inspect(sample.as_bytes())?;
    for (from, to, data, layout) in [
        (
            "<bpmn:dataObject ",
            r#"<bpmn:dataObject isCollection="false" "#,
            0,
            0,
        ),
        ("受領書 &amp; 控え", "副本", 1, 0),
        (r#"name="受領書""#, r#"name="納品書""#, 1, 0),
        (r#" dataStoreRef="Archive""#, "", 1, 0),
        (r#"dc:Bounds x="546""#, r#"dc:Bounds x="556""#, 0, 1),
    ] {
        let (new, _) = super::inspect(sample.replace(from, to).as_bytes())?;
        let report = comparison_report(&old, &new)?;
        assert_eq!(report.count(ChangeKind::Data), data, "{from}");
        assert_eq!(report.count(ChangeKind::Layout), layout, "{from}");
        assert_eq!(report.changes().count(), data + layout);
    }
    Ok(())
}

#[test]
fn data_review_uncertain_pairs_and_duplicate_ids() -> Result<(), Failure> {
    use flow_review::{Origin, ReviewRejection, ReviewSession, review_flows};
    let sample = sample_file("fixtures/store-refs.bpmn")?;
    let (old, _) = super::inspect(sample.as_bytes())?;
    let changed = sample
        .replace("dataObjectReference", "dataStoreReference")
        .replace(r#"dataObjectRef="Doc_1""#, r#"dataStoreRef="Archive""#);
    let (new, _) = super::inspect(changed.as_bytes())?;
    assert_eq!(comparison_report(&old, &new)?.pending_count(), 1);
    let stripped = old.clone().with_data(vec![]);
    assert_eq!(comparison_report(&old, &stripped)?.pending_count(), 3);
    let duplicate = old.clone().with_data(vec![old.data()[0].clone(); 2]);
    let mut session = ReviewSession::<(), ()>::empty();
    assert_eq!(
        review_flows(&session.begin(), &old, &duplicate, Origin::ConfirmedSame),
        Err(ReviewRejection::DuplicateDataId)
    );
    Ok(())
}

#[test]
fn annotation_review_detects_handling_instructions_and_links() -> Result<(), Failure> {
    use flow_review::ChangeKind;
    let source = sample_file("fixtures/annotated-shipping.bpmn")?.replace("\r\n", "\n");
    let (old, _) = super::inspect(source.as_bytes())?;
    let changed = source
        .replace("要冷蔵", "要冷凍")
        .replace(
            r#"sourceRef="Task_3" targetRef="Note_1""#,
            r#"sourceRef="Task_2" targetRef="Note_1""#,
        )
        .replace(
            r#"sourceElement="FlowDI_S_Task_3""#,
            r#"sourceElement="FlowDI_S_Task_2""#,
        );
    let (new, access) = super::inspect(changed.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let report = comparison_report(&old, &new)?;
    assert_eq!(report.changes().count(), 2);
    assert_eq!(report.count(ChangeKind::Annotation), 2);
    let text = alloc::format!("{}", report.without_layout());
    for expected in [
        "ID \"Link_1\"",
        "ID \"Note_1\"",
        "旧版　関連　工程 \"Task_3\" と注釈 \"Note_1\"",
        "新版　関連　工程 \"Task_2\" と注釈 \"Note_1\"",
        "旧版　注釈　\"割れ物 & 要冷蔵\\n伝票を同封\"",
        "新版　注釈　\"割れ物 & 要冷凍\\n伝票を同封\"",
    ] {
        assert!(text.contains(expected), "{text}");
    }
    let moved = source
        .replace(r#"x="600" y="18""#, r#"x="620" y="18""#)
        .replace(r#"x="683" y="124""#, r#"x="685" y="124""#);
    let (shifted, _) = super::inspect(moved.as_bytes())?;
    assert_ne!(old.artifacts(), shifted.artifacts());
    assert_eq!(comparison_report(&old, &shifted)?.changes().count(), 0);
    Ok(())
}

#[test]
fn annotation_review_distinguishes_missing_text_and_explicit_defaults() -> Result<(), Failure> {
    let source = sample_file("fixtures/annotated-shipping.bpmn")?.replace("\r\n", "\n");
    let body = "<bpmn:text>割れ物 &amp; 要冷蔵\n伝票を同封</bpmn:text>";
    let (old, _) = super::inspect(source.replace(body, "").as_bytes())?;
    let revised = source
        .replace(body, "<bpmn:text/>")
        .replace(
            "<bpmn:association ",
            r#"<bpmn:association associationDirection="None" "#,
        )
        .replace(
            "<bpmn:textAnnotation ",
            r#"<bpmn:textAnnotation textFormat="text/plain" "#,
        );
    let (new, _) = super::inspect(revised.as_bytes())?;
    let report = comparison_report(&old, &new)?;
    assert_eq!(report.count(flow_review::ChangeKind::Annotation), 2);
    let text = alloc::format!("{report}");
    assert!(text.contains("旧版　注釈　本文なし"));
    assert!(text.contains("新版　注釈　\"\"　text/plain 明示"));
    assert!(text.contains("None 明示"));
    Ok(())
}

#[test]
fn annotation_review_keeps_uncertain_pairs_pending() -> Result<(), Failure> {
    use flow_review::{ChangeKind, Origin, ReviewRejection, ReviewSession, review_flows};
    let source = sample_file("fixtures/annotated-shipping.bpmn")?;
    let (old, _) = super::inspect(source.as_bytes())?;
    let (renumbered, _) = super::inspect(source.replace("Note_1", "Note_2").as_bytes())?;
    let report = comparison_report(&old, &renumbered)?;
    assert_eq!(report.pending_count(), 2);
    assert_eq!(report.count(ChangeKind::Annotation), 1);
    let text = alloc::format!("{report}");
    assert!(text.contains("旧版　該当なし"));
    assert!(text.contains("新版　該当なし"));
    assert!(text.contains("工程 \"Task_3\" と注釈 \"Note_2\""));
    let swapped = source
        .replace("Note_1", "temporary")
        .replace("Link_1", "Note_1")
        .replace("temporary", "Link_1");
    let (other, _) = super::inspect(swapped.as_bytes())?;
    assert_eq!(comparison_report(&old, &other)?.pending_count(), 2);
    let item = old.artifacts()[0].clone();
    let bad = old.clone().with_artifacts(vec![item.clone(), item]);
    let mut session = ReviewSession::<(), ()>::empty();
    assert_eq!(
        review_flows(&session.begin(), &old, &bad, Origin::ConfirmedSame),
        Err(ReviewRejection::DuplicateAnnotationId)
    );
    Ok(())
}

#[test]
fn annotation_review_respects_nested_parent_and_text() -> Result<(), Failure> {
    use flow_review::ChangeKind;
    let source = sample_file("fixtures/inner-annotations.bpmn")?;
    let (old, _) = super::inspect(source.as_bytes())?;
    let (revised, _) = super::inspect(source.replace("数量", "重量").as_bytes())?;
    let report = comparison_report(&old, &revised)?;
    assert_eq!(report.count(ChangeKind::Annotation), 1);
    let text = alloc::format!("{report}");
    assert!(text.contains("箱 & 重量"));
    assert!(text.contains("親 \"SubProcess_2\""));
    assert!(!text.contains("倉庫で照合"));
    let input = source.replace("SubProcess_2", "ChangedParent");
    let (other, _) = super::inspect(input.as_bytes())?;
    let report = comparison_report(&old, &other)?;
    let pending = report
        .changes()
        .filter(|c| {
            c.kind() == ChangeKind::Pending
                && matches!(c.row(), flow_review::FlowReview::Annotation { .. })
        })
        .count();
    assert_eq!(pending, 2);
    Ok(())
}

#[test]
fn annotation_text_and_independent_order_round_trip() -> Result<(), Failure> {
    use flow_domain::Artifact;
    let input = sample_file("fixtures/annotated-shipping.bpmn")?.replace("\r\n", "\n");
    let original = "<bpmn:text>割れ物 &amp; 要冷蔵\n伝票を同封</bpmn:text>";
    for (element, expected) in [
        (original, Some("割れ物 & 要冷蔵\n伝票を同封")),
        ("", None),
        ("<bpmn:text/>", Some("")),
        (
            "<bpmn:text><![CDATA[ A < B ]]></bpmn:text>",
            Some(" A < B "),
        ),
        ("<bpmn:text>   </bpmn:text>", Some("   ")),
    ] {
        let sample = input.replace(original, element);
        let (p, access) = super::inspect(sample.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        assert_eq!((p.nodes().len(), p.flows().len()), (7, 7));
        assert!(
            matches!(p.artifacts(),[Artifact::Association {layout,shape_refs:(true,true),..},Artifact::Annotation{text,..}] if text.as_deref()==expected && layout.points().len()==3)
        );
        assert_eq!(p.plane().last().map(|a| a.id().as_str()), Some("Link_1"));
        let saved = xml(&p)?;
        assert_eq!(read_bpmn(saved.as_bytes())?, p);
    }
    Ok(())
}

#[test]
fn annotation_removed_source_keeps_text_without_stale_di() -> Result<(), Failure> {
    let input = sample_file("fixtures/annotated-shipping.bpmn")?;
    let (p, _) = super::inspect(input.as_bytes())?;
    assert_eq!(p.comparison_limits().unsupported_model(), 2);
    assert_eq!(p.limits().unsupported_model(), 0);
    let task = ElementId::parse("Task_3").map_err(|_| Failure::InvalidId)?;
    let removed = p.removed(&task).map_err(Failure::Edit)?;
    let saved = xml(&removed)?;
    assert!(saved.contains("Note_1") && !saved.contains("Link_1"));
    assert_eq!(read_bpmn(saved.as_bytes())?, removed);
    Ok(())
}

#[test]
fn annotation_explicit_defaults_and_qualified_refs() -> Result<(), Failure> {
    let text = sample_file("fixtures/annotated-shipping.bpmn")?
        .replace(
            "<bpmn:definitions ",
            r#"<bpmn:definitions xmlns:here="urn:example:shipping" "#,
        )
        .replace(
            "<bpmn:association ",
            r#"<bpmn:association associationDirection="None" "#,
        )
        .replace(
            "<bpmn:textAnnotation ",
            r#"<bpmn:textAnnotation textFormat="text/plain" "#,
        )
        .replace(r#"targetRef="Note_1""#, r#"targetRef="here:Note_1""#);
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let saved = xml(&p)?;
    assert!(
        saved.contains(r#"associationDirection="None""#)
            && saved.contains(r#"textFormat="text/plain""#)
    );
    Ok(())
}

#[test]
fn annotation_invalid_or_unsupported_content_cannot_be_saved() -> Result<(), Failure> {
    let text = sample_file("fixtures/annotated-shipping.bpmn")?;
    for (from, to) in [
        (
            "<bpmn:association ",
            r#"<bpmn:association associationDirection="One" "#,
        ),
        (
            "<bpmn:textAnnotation ",
            r#"<bpmn:textAnnotation textFormat="text/html" "#,
        ),
        ("<bpmn:text>", "<bpmn:text><bpmn:text/>"),
        ("<bpmn:text>", "<bpmn:text/><bpmn:text>"),
        (r#"targetRef="Note_1""#, r#"targetRef="missing""#),
        (
            r#"sourceRef="Task_3" targetRef="Note_1""#,
            r#"sourceRef="Gateway_X" targetRef="Note_1""#,
        ),
        (
            r#"targetElement="LabelBox""#,
            r#"targetElement="FlowDI_S_Task_3""#,
        ),
        (r#"targetRef="Note_1""#, r#"targetRef="Task_1""#),
    ] {
        let sample = text.replace(from, to);
        assert_ne!(sample, text);
        let (p, access) = super::inspect(sample.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn property_addition_removal_and_state_id_are_independent() -> Result<(), Failure> {
    use flow_domain::ParameterChange as Change;
    let xml = task_io_sample(
        r#"<bpmn:property id="field"><bpmn:dataState id="state"/></bpmn:property>"#,
    )?;
    let (p, _) = super::inspect(xml.as_bytes())?;
    let task = &key("Task_1")?;
    let id = &key("field")?;
    let next = p
        .added_property(task, key("extra")?, Some("追加"))
        .map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&next)?)?, next);
    for (old, new) in [(&p, &next), (&next, &p)] {
        let report = comparison_report(old, new)?;
        assert_eq!(report.count(flow_review::ChangeKind::Property), 1);
        let text = alloc::format!("{}", report.without_layout());
        assert!(text.contains("宣言なし") && text.contains("extra") && text.contains("追加"));
    }
    let named = p
        .changed_parameter(task, id, Change::StateName(Some("待機")))
        .map_err(Failure::Edit)?;
    let cleared = named
        .changed_parameter(task, id, Change::StateName(None))
        .map_err(Failure::Edit)?;
    assert_eq!(cleared, p);
    assert_eq!(read_bpmn(&write_bpmn(&cleared)?)?, p);
    Ok(())
}

#[test]
fn property_state_persists_and_compares_by_id() -> Result<(), Failure> {
    use flow_review::ChangeKind;
    let a = r#"<bpmn:property id="field" name="値"><bpmn:dataState id="pending" name="確認 &amp; 承認待ち"/></bpmn:property>"#;
    let b = r#"<bpmn:property id="alt"><bpmn:dataState/></bpmn:property>"#;
    let input = task_io_sample(&alloc::format!("{a}{b}"))?;
    let (p, access) = super::inspect(input.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let renamed = p
        .renamed(&key("Task_1")?, Some("照合"))
        .map_err(Failure::Edit)?;
    let saved = read_bpmn(&write_bpmn(&renamed)?)?;
    assert_eq!(saved, renamed);
    let props = saved.task_properties(&key("Task_1")?);
    assert_eq!(
        props[0].state.as_ref().and_then(|s| s.name.as_deref()),
        Some("確認 & 承認待ち")
    );
    assert!(props[1].state.is_some());
    let (reordered, _) = super::inspect(task_io_sample(&alloc::format!("{b}{a}"))?.as_bytes())?;
    assert_eq!(comparison_report(&p, &reordered)?.changes().count(), 0);
    let other = input
        .replace("確認 &amp; 承認待ち", "承認済み")
        .replace(">field<", ">alt<");
    let (changed, _) = super::inspect(other.as_bytes())?;
    let report = comparison_report(&p, &changed)?;
    assert_eq!(report.count(ChangeKind::Property), 1);
    assert_eq!(report.count(ChangeKind::DataLink), 1);
    let text = alloc::format!("{}", report.without_layout());
    assert!(text.contains("承認済み") && text.contains("確認 & 承認待ち"));
    Ok(())
}

#[test]
fn property_state_change_is_independent_of_link_and_layout() -> Result<(), Failure> {
    let sample = sample_file("fixtures/data-links.bpmn")?;
    let (p, _) = super::inspect(sample.as_bytes())?;
    for change in [
        sample.replace("__targetRef_placeholder", "改名"),
        task_io_sample(
            r#"<bpmn:property id="field" name="__targetRef_placeholder"><bpmn:dataState/></bpmn:property>"#,
        )?,
    ] {
        let (q, access) = super::inspect(change.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        for (a, b) in [(&p, &q), (&q, &p)] {
            let report = comparison_report(a, b)?;
            assert_eq!(report.changes().count(), 1);
            assert_eq!(report.count(flow_review::ChangeKind::Property), 1);
        }
    }
    Ok(())
}

#[test]
fn property_state_rejects_multiple_children_and_misplaced_content() -> Result<(), Failure> {
    let valid = task_io_sample(
        r#"<bpmn:property id="field"><bpmn:dataState name="確認中"/></bpmn:property>"#,
    )?;
    let (old, _) = super::inspect(valid.as_bytes())?;
    for child in [
        "<bpmn:dataState/><bpmn:dataState/>",
        "<bpmn:dataState><bpmn:dataState/></bpmn:dataState>",
        "<bpmn:dataState>未処理</bpmn:dataState>",
        "<bpmn:unknown/>",
    ] {
        let input = task_io_sample(&alloc::format!(
            r#"<bpmn:property id="field">{child}</bpmn:property>"#
        ))?;
        let (p, access) = super::inspect(input.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
        assert_eq!(
            comparison_report(&old, &p)?.count(flow_review::ChangeKind::Property),
            0
        );
        assert_eq!(p.data_links().len(), 2);
    }
    let duplicate = task_io_sample(
        r#"<bpmn:property id="field"><bpmn:dataState id="store"/></bpmn:property>"#,
    )?;
    assert!(super::inspect(duplicate.as_bytes()).is_err());
    Ok(())
}

#[test]
fn data_links_review_slot_and_layout() -> Result<(), Failure> {
    use flow_review::{ChangeKind, LayoutVisibility};
    let sample = sample_file("fixtures/data-links.bpmn")?.replace(
        "<bpmn:property ",
        r#"<bpmn:property id="alternate"/><bpmn:property "#,
    );
    let changed = sample
        .replace(">field<", ">alternate<")
        .replace(r#"x="250" y="65""#, r#"x="260" y="65""#);
    let (old, _) = super::inspect(sample.as_bytes())?;
    let (new, _) = super::inspect(changed.as_bytes())?;
    assert_eq!(read_bpmn(&write_bpmn(&new)?)?, new);
    let report = comparison_report(&old, &new)?;
    assert_eq!(report.count(ChangeKind::Layout), 1);
    assert_eq!(report.count(ChangeKind::DataLink), 1);
    assert_eq!(report.visible_changes(LayoutVisibility::Hidden).count(), 1);
    assert!(alloc::format!("{report}").contains("(260, 65)"));
    let text = alloc::format!("{}", report.without_layout());
    assert!(text.contains("alternate") && text.contains("field"));
    assert!(text.contains("入力") && !text.contains("(260, 65)"));
    Ok(())
}

#[test]
fn data_links_review_missing_direction_and_output() -> Result<(), Failure> {
    use flow_review::ChangeKind;
    let sample = sample_file("fixtures/data-links.bpmn")?;
    let (old, _) = super::inspect(sample.as_bytes())?;
    let output = sample.replace(
        "<bpmn:targetRef>store",
        "<bpmn:sourceRef>field</bpmn:sourceRef><bpmn:targetRef>store",
    );
    let (new, _) = super::inspect(output.as_bytes())?;
    let report = comparison_report(&old, &new)?;
    assert_eq!(report.count(ChangeKind::DataLink), 1);
    let text = alloc::format!("{report}");
    assert!(text.contains("出力") && text.contains("工程内項目の指定なし"));
    let mut links = old.data_links().to_vec();
    links[0].input = false;
    links.pop();
    let other = old.clone().with_data_links(links);
    let report = comparison_report(&old, &other)?;
    assert_eq!(report.pending_count(), 2);
    assert_eq!(report.changes().count(), 2);
    Ok(())
}

#[test]
fn data_links_review_target_and_duplicates() -> Result<(), Failure> {
    use flow_review::{ChangeKind, Origin, ReviewRejection, ReviewSession, review_flows};
    let sample = sample_file("fixtures/data-links.bpmn")?;
    let (old, _) = super::inspect(sample.as_bytes())?;
    let mut links = old.data_links().to_vec();
    links[0].data = key("store")?;
    links[1].task = key("Other")?;
    let other = old.clone().with_data_links(links);
    assert_eq!(
        comparison_report(&old, &other)?.count(ChangeKind::DataLink),
        2
    );
    let mut session = ReviewSession::<(), ()>::empty();
    let dup = old
        .clone()
        .with_data_links(vec![old.data_links()[0].clone(); 2]);
    assert_eq!(
        review_flows(&session.begin(), &old, &dup, Origin::ConfirmedSame),
        Err(ReviewRejection::DuplicateDataLinkId)
    );
    Ok(())
}

#[test]
fn data_links_keep_direction_and_waypoints_on_import() -> Result<(), Failure> {
    let input = sample_file("fixtures/data-links.bpmn")?;
    let (p, access) = super::inspect(input.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p.limits().unsupported_diagram(), 0);
    assert_eq!(p.limits().unsupported_model(), 0);
    assert!(p.flows().is_empty());
    assert_eq!(p.visible_data_links().count(), 2);
    assert!(p.names_only());
    assert!(read_bpmn(input.as_bytes()).is_err());
    check_data_paths(&p)?;
    let changed = p
        .renamed(&key("Task_1")?, Some("申請を確認"))
        .map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&changed)?)?, changed);
    assert_eq!(comparison_report(&p, &changed)?.changes().count(), 1);
    Ok(())
}

#[test]
fn data_links_properties_and_shape_refs_round_trip() -> Result<(), Failure> {
    let input = sample_file("fixtures/data-links.bpmn")?
        .replace("__targetRef_placeholder", "申請書 &amp; 受領記録")
        .replace(
            "<bpmn:targetRef>store",
            "<bpmn:sourceRef>field</bpmn:sourceRef><bpmn:targetRef>store",
        )
        .replace(r#" targetElement="task_di""#, "");
    let (p, access) = super::inspect(input.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p.data_links()[0].shape_refs, (true, false));
    assert_eq!(p.data_links()[1].shape_refs, (true, true));
    let saved = xml(&p)?;
    assert!(saved.contains("申請書 &amp; 受領記録"));
    assert!(saved.contains(r#"sourceElement="FlowDI_S_form""#));
    assert!(saved.contains("<bpmn:sourceRef>field</bpmn:sourceRef>"));
    assert_eq!(p, read_bpmn(saved.as_bytes())?);
    Ok(())
}

#[test]
fn data_links_reject_input_after_output() -> Result<(), Failure> {
    let input = sample_file("fixtures/data-links.bpmn")?.replace(
        "</bpmn:dataOutputAssociation>",
        r#"</bpmn:dataOutputAssociation><bpmn:dataInputAssociation id="later"><bpmn:sourceRef>form</bpmn:sourceRef><bpmn:targetRef>field</bpmn:targetRef></bpmn:dataInputAssociation>"#,
    ).replace(
        "</bpmndi:BPMNPlane>",
        r#"<bpmndi:BPMNEdge id="late_di" bpmnElement="later"><di:waypoint x="90" y="65"/><di:waypoint x="250" y="160"/></bpmndi:BPMNEdge></bpmndi:BPMNPlane>"#,
    );
    let (p, access) = super::inspect(input.as_bytes())?;
    assert_eq!(p.data_links().len(), 3);
    assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
    assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    Ok(())
}

#[test]
fn data_links_reject_extra_properties_and_settings() -> Result<(), Failure> {
    let input = sample_file("fixtures/data-links.bpmn")?;
    for (from, to) in [
        (
            "<bpmn:property ",
            r#"<bpmn:property itemSubjectRef="Other" "#,
        ),
        (
            "<bpmn:dataInputAssociation ",
            r#"<bpmn:dataInputAssociation name="not handled" "#,
        ),
        ("<bpmn:sourceRef>", r#"<bpmn:sourceRef id="source">"#),
        (
            "<bpmn:property ",
            r#"<bpmn:property id="unknown"><bpmn:dataState id="closed" unknown="true"/></bpmn:property><bpmn:property "#,
        ),
        (
            "<bpmn:property ",
            "<bpmn:ioSpecification><bpmn:inputSet/><bpmn:outputSet/></bpmn:ioSpecification><bpmn:property ",
        ),
    ] {
        let (p, access) = super::inspect(input.replace(from, to).as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)), "{to}");
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

fn check_data_paths(p: &Process) -> Result<(), Failure> {
    let [a, b] = p.data_links() else {
        return Err(Failure::RoundTripMismatch);
    };
    assert!(a.input && !b.input);
    assert_eq!((&a.data, &a.task), (&key("form")?, &key("Task_1")?));
    assert_eq!((&b.data, &b.task), (&key("store")?, &a.task));
    assert_eq!(a.layout.points().len(), 3);
    assert_eq!(a.layout.points()[1].x().to_bits(), 250_f64.to_bits());
    assert_eq!(b.layout.points()[2].x().to_bits(), 460_f64.to_bits());
    Ok(())
}

fn task_io_sample(spec: &str) -> Result<String, Failure> {
    Ok(sample_file("fixtures/data-links.bpmn")?.replace(
        r#"<bpmn:property id="field" name="__targetRef_placeholder"/>"#,
        spec,
    ))
}

const INPUT_ONLY: &str = r#"<bpmn:ioSpecification><bpmn:dataInput id="field"/><bpmn:inputSet><bpmn:dataInputRefs>field</bpmn:dataInputRefs></bpmn:inputSet><bpmn:outputSet/></bpmn:ioSpecification>"#;

#[test]
fn task_io_input_only_accepts_an_empty_output_set() -> Result<(), Failure> {
    let input = task_io_sample(INPUT_ONLY)?;
    let (p, access) = super::inspect(input.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert!(p.names_only());
    let spec = p
        .task_io(&key("Task_1")?)
        .ok_or(Failure::RoundTripMismatch)?;
    assert_eq!(spec.inputs()[0].id, key("field")?);
    assert_eq!(spec.input_sets()[0].members, [key("field")?]);
    assert!(spec.outputs().is_empty());
    assert!(spec.output_sets()[0].members.is_empty());
    assert_eq!(p, read_bpmn(&write_bpmn(&p)?)?);
    Ok(())
}

#[test]
fn task_io_preserves_order_sets_and_associations_after_rename() -> Result<(), Failure> {
    let input=task_io_sample(r#"<bpmn:ioSpecification id="spec">
      <bpmn:dataInput id="field" name="品目 &amp; 数量" isCollection="true"/>
      <bpmn:dataInput id="other"/>
      <bpmn:dataOutput id="result" isCollection="false"/>
      <bpmn:inputSet id="first" name="一括"><bpmn:dataInputRefs>other</bpmn:dataInputRefs><bpmn:dataInputRefs>field</bpmn:dataInputRefs></bpmn:inputSet>
      <bpmn:inputSet><bpmn:dataInputRefs>field</bpmn:dataInputRefs></bpmn:inputSet>
      <bpmn:outputSet id="last"><bpmn:dataOutputRefs>result</bpmn:dataOutputRefs></bpmn:outputSet>
    </bpmn:ioSpecification>"#)?.replace("<bpmn:targetRef>store","<bpmn:sourceRef>result</bpmn:sourceRef><bpmn:targetRef>store");
    let (p, access) = super::inspect(input.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let task = key("Task_1")?;
    check_io_spec(p.task_io(&task).ok_or(Failure::RoundTripMismatch)?)?;
    assert_eq!(p.data_links()[1].slot, Some(key("result")?));
    let renamed = p.renamed(&task, Some("確認")).map_err(Failure::Edit)?;
    let copy = read_bpmn(&write_bpmn(&renamed)?)?;
    assert_eq!(copy, renamed);
    check_data_paths(&copy)?;
    assert_eq!(comparison_report(&p, &copy)?.changes().count(), 1);
    Ok(())
}

fn check_io_spec(spec: &flow_domain::IoSpecification) -> Result<(), Failure> {
    assert_eq!(spec.id(), Some(&key("spec")?));
    assert_eq!(spec.inputs()[0].name.as_deref(), Some("品目 & 数量"));
    assert_eq!(spec.inputs()[0].collection, Some(true));
    assert_eq!(spec.outputs()[0].collection, Some(false));
    assert_eq!(spec.input_sets()[0].members, [key("other")?, key("field")?]);
    assert_eq!(spec.input_sets()[1].members, [key("field")?]);
    assert_eq!(spec.output_sets()[0].members, [key("result")?]);
    assert_eq!(spec.input_sets()[0].name.as_deref(), Some("一括"));
    assert_eq!(spec.output_sets()[0].id, Some(key("last")?));
    Ok(())
}

#[test]
fn task_io_review_compares_sets_values_and_order() -> Result<(), Failure> {
    use flow_review::ChangeKind;
    let pair = "<bpmn:dataInputRefs>field</bpmn:dataInputRefs><bpmn:dataInputRefs>extra</bpmn:dataInputRefs>";
    let input = task_io_sample(INPUT_ONLY)?
        .replace(
            "<bpmn:inputSet>",
            r#"<bpmn:dataInput id="extra"/><bpmn:inputSet name="申請">"#,
        )
        .replace("<bpmn:dataInputRefs>field</bpmn:dataInputRefs>", pair);
    let (old, _) = super::inspect(input.as_bytes())?;
    for changed in [
        input.replace("name=\"申請\"","name=\"再申請\""),
        input.replace("id=\"extra\"","id=\"extra\" name=\"追加\""),
        input.replace("id=\"extra\"","id=\"extra\" isCollection=\"true\""),
        input.replace("<bpmn:ioSpecification>","<bpmn:ioSpecification id=\"spec\">"),
        input.replace(pair,"<bpmn:dataInputRefs>extra</bpmn:dataInputRefs><bpmn:dataInputRefs>field</bpmn:dataInputRefs>"),
        input.replace("<bpmn:outputSet/>","<bpmn:inputSet/><bpmn:outputSet/>"),
    ] {
        let (new,access)=super::inspect(changed.as_bytes())?;
        assert_eq!(access,crate::DocumentAccess::Import);
        let report=comparison_report(&old,&new)?;
        assert_eq!(report.count(ChangeKind::TaskIo),1);
        assert_eq!(report.changes().count(),1);
        let text=alloc::format!("{}",report.without_layout());
        assert!(text.contains("1. タスクの入出力仕様"));
        assert!(text.contains("入力集合 1　\"申請\"　参照 2件 \"field\" \"extra\""));
    }
    Ok(())
}

#[test]
fn task_io_review_default_pending_and_layout() -> Result<(), Failure> {
    use flow_review::ChangeKind;
    let input = task_io_sample(INPUT_ONLY)?;
    let (old, _) = super::inspect(input.as_bytes())?;
    let (explicit, _) = super::inspect(
        input
            .replace("id=\"field\"", "id=\"field\" isCollection=\"false\"")
            .as_bytes(),
    )?;
    assert_ne!(old, explicit);
    assert_eq!(comparison_report(&old, &explicit)?.changes().count(), 0);
    let source = sample_file("fixtures/data-links.bpmn")?;
    let (without, _) = super::inspect(source.as_bytes())?;
    for (a, b) in [(&old, &without), (&without, &old)] {
        let report = comparison_report(a, b)?;
        assert_eq!(report.pending_count(), 1);
        assert!(alloc::format!("{report}").contains("解決済みの入出力仕様なし"));
    }
    let changed = input
        .replace("<bpmn:outputSet/>", "<bpmn:outputSet name=\"通知\"/>")
        .replace("x=\"220\"", "x=\"224\"");
    let (new, _) = super::inspect(changed.as_bytes())?;
    let report = comparison_report(&old, &new)?;
    assert_eq!(report.count(ChangeKind::Layout), 1);
    assert_eq!(report.count(ChangeKind::TaskIo), 1);
    assert!(alloc::format!("{}", report.without_layout()).contains("出力集合 1　\"通知\""));
    Ok(())
}

#[test]
fn task_io_rejects_members_of_another_task() -> Result<(), Failure> {
    let other = INPUT_ONLY.replace("field", "foreign");
    let sample=task_io_sample(INPUT_ONLY)?
        .replace("</bpmn:process>",&alloc::format!(r#"<bpmn:task id="B">{other}</bpmn:task></bpmn:process>"#))
        .replace("</bpmndi:BPMNPlane>",r#"<bpmndi:BPMNShape bpmnElement="B"><dc:Bounds x="20" y="360" width="100" height="80"/></bpmndi:BPMNShape></bpmndi:BPMNPlane>"#);
    assert_eq!(
        super::inspect(sample.as_bytes())?.1,
        crate::DocumentAccess::Import
    );
    let changed = sample.replace(
        ">field</bpmn:dataInputRefs>",
        ">foreign</bpmn:dataInputRefs>",
    );
    let (p, access) = super::inspect(changed.as_bytes())?;
    assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
    assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    Ok(())
}

#[test]
fn task_io_incomplete_or_foreign_members_cannot_be_saved() -> Result<(), Failure> {
    let original = task_io_sample(INPUT_ONLY)?;
    let member = "<bpmn:dataInputRefs>field</bpmn:dataInputRefs>";
    for changed in [
        original.replace(member,""),
        original.replace(member,&alloc::format!("{member}{member}")),
        original.replace(member,"<bpmn:dataInputRefs>unknown</bpmn:dataInputRefs>"),
        original.replace(member,"<bpmn:dataInputRefs>form</bpmn:dataInputRefs>"),
        original.replace("dataInputRefs","dataOutputRefs"),
        original.replace("<bpmn:outputSet/>",""),
        original.replace("<bpmn:outputSet/>","<bpmn:outputSet><bpmn:dataOutputRefs>field</bpmn:dataOutputRefs></bpmn:outputSet>"),
        original.replace("<bpmn:dataInput ",r#"<bpmn:dataInput itemSubjectRef="unknown" "#),
        original.replace("</bpmn:inputSet>","<bpmn:optionalInputRefs>outside</bpmn:optionalInputRefs></bpmn:inputSet>"),
        original.replace("userTask","sendTask"),
        original.replace("</bpmn:ioSpecification>","</bpmn:ioSpecification><bpmn:ioSpecification><bpmn:inputSet/><bpmn:outputSet/></bpmn:ioSpecification>"),
    ] {
        let (p,access)=super::inspect(changed.as_bytes())?;
        assert!(matches!(access,crate::DocumentAccess::ReadOnly(_)),"{changed}");
        assert_eq!(write_bpmn(&p),Err(Failure::ReviewOnly));
    }
    Ok(())
}

const IO_RULES: &str = r#"<bpmn:ioSpecification>
<bpmn:dataInput id="field"/><bpmn:dataInput id="extra"/>
<bpmn:dataOutput id="result"/>
<bpmn:inputSet id="request">
  <bpmn:dataInputRefs>field</bpmn:dataInputRefs>
  <bpmn:optionalInputRefs>field</bpmn:optionalInputRefs>
  <bpmn:whileExecutingInputRefs>field</bpmn:whileExecutingInputRefs>
  <bpmn:outputSetRefs>response</bpmn:outputSetRefs>
</bpmn:inputSet>
<bpmn:inputSet><bpmn:dataInputRefs>extra</bpmn:dataInputRefs></bpmn:inputSet>
<bpmn:outputSet id="response">
  <bpmn:dataOutputRefs>result</bpmn:dataOutputRefs>
  <bpmn:optionalOutputRefs>result</bpmn:optionalOutputRefs>
  <bpmn:whileExecutingOutputRefs>result</bpmn:whileExecutingOutputRefs>
  <bpmn:inputSetRefs>request</bpmn:inputSetRefs>
</bpmn:outputSet>
</bpmn:ioSpecification>"#;

fn detached_task(content: &str) -> Result<String, Failure> {
    let mut xml = sample_file("fixtures/data-links.bpmn")?;
    for (start, end, body) in [
        ("<bpmn:property", "</bpmn:userTask>", content),
        ("<bpmndi:BPMNEdge", "</bpmndi:BPMNPlane>", ""),
    ] {
        let at = xml.find(start).ok_or(Failure::RoundTripMismatch)?;
        let until = xml.find(end).ok_or(Failure::RoundTripMismatch)?;
        xml.replace_range(at..until, body);
    }
    Ok(xml)
}

#[test]
fn data_links_append_input_before_existing_output_preserves_waypoints() -> Result<(), Failure> {
    let (p, access) = super::inspect(task_io_sample(IO_RULES)?.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let id = key("added")?;
    let connection = flow_domain::DataConnection {
        task: &key("Task_1")?,
        slot: &key("extra")?,
        data: &key("store")?,
        input: true,
    };
    let next = p
        .connected_data(id.clone(), connection)
        .map_err(Failure::Edit)?;
    let copy = read_bpmn(&write_bpmn(&next)?)?;
    assert_eq!(copy, next);
    let [a, b, c] = copy.data_links() else {
        return Err(Failure::RoundTripMismatch);
    };
    assert_eq!([a, c], [&p.data_links()[0], &p.data_links()[1]]);
    assert_eq!(b.id, id);
    assert_eq!(copy.plane().last().map(|item| item.id()), Some(&id));
    assert_eq!(comparison_report(&p, &copy)?.pending_count(), 1);
    assert_eq!(copy.removed_data_link(&id).map_err(Failure::Edit)?, p);
    Ok(())
}

#[test]
fn data_links_removing_last_keeps_property_without_assignment() -> Result<(), Failure> {
    let xml = sample_file("fixtures/data-links.bpmn")?;
    let (p, access) = super::inspect(xml.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let less = p.removed_data_link(&key("load")?).map_err(Failure::Edit)?;
    let reopened = read_bpmn(&write_bpmn(&less)?)?;
    assert_eq!(less, reopened);
    let empty = reopened
        .removed_data_link(&key("send")?)
        .map_err(Failure::Edit)?;
    let copy = read_bpmn(&write_bpmn(&empty)?)?;
    assert!(copy.data_links().is_empty());
    assert_eq!(copy.task_properties(&key("Task_1")?)[0].id, key("field")?);
    assert_eq!(copy.data(), p.data());
    assert_eq!(empty, copy);
    Ok(())
}

#[test]
fn task_parameter_without_links_keeps_states_and_set_rules() -> Result<(), Failure> {
    let task = key("Task_1")?;
    let property = r#"<bpmn:property id="local"><bpmn:dataState id="Parameter_9" name="入力中"/></bpmn:property>"#;
    let spec = IO_RULES.replace(
        r#"<bpmn:dataInput id="field"/>"#,
        r#"<bpmn:dataInput id="field"><bpmn:dataState id="pending"/></bpmn:dataInput>"#,
    );
    for content in [
        String::from(property),
        spec.clone(),
        alloc::format!("{spec}{property}"),
    ] {
        let (p, access) = super::inspect(detached_task(&content)?.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        assert!(p.data_links().is_empty() && !p.names_only());
        assert_eq!(p, read_bpmn(&write_bpmn(&p)?)?);
        assert_eq!(
            p.task_io(&task).is_some(),
            content.contains("ioSpecification")
        );
        if content.contains("property") {
            assert_eq!(
                p.task_properties(&task)[0]
                    .state
                    .as_ref()
                    .and_then(|s| s.name.as_deref()),
                Some("入力中")
            );
            assert!(
                p.added_parameter(&task, key("Parameter_9")?, (false, None))
                    .is_err()
            );
        }
        check_parameter_output(p)?;
    }
    Ok(())
}

fn check_parameter_output(p: Process) -> Result<(), Failure> {
    let task = key("Task_1")?;
    let changed = p
        .added_parameter(&task, key("add")?, (false, None))
        .map_err(Failure::Edit)?;
    let copy = read_bpmn(&write_bpmn(&changed)?)?;
    assert_eq!(copy, changed);
    assert_eq!(copy.task_properties(&task), p.task_properties(&task));
    if let Some(io) = p.task_io(&task) {
        assert_eq!(
            io.inputs()[0].state.as_ref().and_then(|s| s.id.as_ref()),
            Some(&key("pending")?)
        );
        assert!(p.added_parameter(&task, key("add")?, (true, None)).is_err());
        let updated = copy.task_io(&task).ok_or(Failure::RoundTripMismatch)?;
        assert_eq!(updated.input_sets(), io.input_sets());
        let mut expected = io.output_sets()[0].clone();
        expected.members.push(key("add")?);
        assert_eq!(updated.output_sets(), [expected]);
        assert_eq!(
            comparison_report(&p, &copy)?.count(flow_review::ChangeKind::TaskIo),
            1
        );
    }
    Ok(())
}

#[test]
fn task_parameter_without_links_protects_unsupported_content() -> Result<(), Failure> {
    let xml = detached_task(INPUT_ONLY)?;
    for input in [
        xml.replace("userTask","serviceTask"),
        xml.replace("dataInput id=",r#"dataInput itemSubjectRef="other" id="#),
        xml.replace(">field<",">missing<"),
        xml.replace("<bpmn:ioSpecification>",r#"<bpmn:property id="before"/><bpmn:ioSpecification>"#),
        xml.replace("</bpmn:userTask>",r#"<bpmn:dataInputAssociation id="broken"><bpmn:targetRef>missing</bpmn:targetRef></bpmn:dataInputAssociation></bpmn:userTask>"#),
        detached_task(r#"<bpmn:property id="local"/>"#)?.replace("userTask","serviceTask"),
    ] {
        let (p,access) = super::inspect(input.as_bytes())?;
        assert!(matches!(access,crate::DocumentAccess::ReadOnly(_)), "{input}");
        assert_eq!(write_bpmn(&p),Err(Failure::ReviewOnly));
    }
    Ok(())
}

fn io_with_states() -> Result<String, Failure> {
    task_io_sample(&IO_RULES.replace(r#"<bpmn:dataInput id="field"/>"#,r#"<bpmn:dataInput id="field"><bpmn:dataState id="pending" name="申請 &amp; 回答待ち"/></bpmn:dataInput>"#)
        .replace(r#"<bpmn:dataOutput id="result"/>"#,r#"<bpmn:dataOutput id="result"><bpmn:dataState name="承認済み"/></bpmn:dataOutput>"#))
}

#[test]
fn task_io_state_stays_on_its_parameter_after_rename() -> Result<(), Failure> {
    let source = io_with_states()?;
    let (p, access) = super::inspect(source.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let task = key("Task_1")?;
    let renamed = p.renamed(&task, Some("状態確認")).map_err(Failure::Edit)?;
    let copy = read_bpmn(&write_bpmn(&renamed)?)?;
    assert_eq!(copy, renamed);
    let spec = copy.task_io(&task).ok_or(Failure::RoundTripMismatch)?;
    let state = spec.inputs()[0]
        .state
        .as_ref()
        .ok_or(Failure::RoundTripMismatch)?;
    assert_eq!(state.id, Some(key("pending")?));
    assert_eq!(state.name.as_deref(), Some("申請 & 回答待ち"));
    assert!(spec.inputs()[1].state.is_none());
    assert_eq!(
        spec.outputs()[0]
            .state
            .as_ref()
            .and_then(|s| s.name.as_deref()),
        Some("承認済み")
    );
    assert_eq!(comparison_report(&p, &copy)?.changes().count(), 1);
    Ok(())
}

#[test]
fn task_io_state_presence_id_and_name_are_reviewed() -> Result<(), Failure> {
    let source = io_with_states()?;
    let (old, _) = super::inspect(source.as_bytes())?;
    for changed in [
        source.replace("pending", "newState"),
        source.replace("承認済み", "差戻し"),
        source.replace(r#"<bpmn:dataState name="承認済み"/>"#, "<bpmn:dataState/>"),
        source.replace(r#"<bpmn:dataState name="承認済み"/>"#, ""),
    ] {
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        assert_eq!(p, read_bpmn(&write_bpmn(&p)?)?);
        for (a, b) in [(&old, &p), (&p, &old)] {
            let report = comparison_report(a, b)?;
            assert_eq!(report.count(flow_review::ChangeKind::TaskIo), 1);
            let text = alloc::format!("{}", report.without_layout());
            assert!(text.contains("状態 ID \"pending\"　\"申請 & 回答待ち\""));
            assert!(text.contains("状態 \"承認済み\""));
        }
    }
    Ok(())
}

#[test]
fn task_io_state_rejects_wrong_owner_duplicates_and_unknown_content() -> Result<(), Failure> {
    let source = io_with_states()?;
    for changed in [
        source.replace("name=\"承認済み\"", "unknown=\"true\""),
        source.replace("</bpmn:dataOutput>", "<bpmn:dataState/></bpmn:dataOutput>"),
        source.replace("</bpmn:inputSet>", "<bpmn:dataState/></bpmn:inputSet>"),
        source.replace(
            "name=\"承認済み\"/>",
            "name=\"承認済み\"><bpmn:dataState/></bpmn:dataState>",
        ),
        source.replace("name=\"承認済み\"/>", ">状態</bpmn:dataState>"),
    ] {
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    assert!(super::inspect(source.replace("id=\"pending\"", "id=\"field\"").as_bytes()).is_err());
    Ok(())
}

#[test]
fn task_io_rules_preserve_subsets_and_counterparts() -> Result<(), Failure> {
    let source = task_io_sample(IO_RULES)?;
    let (p, access) = super::inspect(source.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let task = key("Task_1")?;
    let renamed = p.renamed(&task, Some("確認")).map_err(Failure::Edit)?;
    let copy = read_bpmn(&write_bpmn(&renamed)?)?;
    assert_eq!(copy, renamed);
    let spec = copy.task_io(&task).ok_or(Failure::RoundTripMismatch)?;
    let input = &spec.input_sets()[0];
    let output = &spec.output_sets()[0];
    assert_eq!(input.optional, [key("field")?]);
    assert_eq!(input.while_executing, input.optional);
    assert_eq!(input.counterparts, [key("response")?]);
    assert_eq!(output.while_executing, [key("result")?]);
    assert_eq!(output.optional, output.while_executing);
    assert_eq!(output.counterparts, [key("request")?]);
    Ok(())
}

#[test]
fn task_io_rules_are_visible_in_report() -> Result<(), Failure> {
    let source = task_io_sample(IO_RULES)?;
    let (p, _) = super::inspect(source.as_bytes())?;
    for tag in [
        "optionalInputRefs",
        "optionalOutputRefs",
        "whileExecutingInputRefs",
        "whileExecutingOutputRefs",
        "outputSetRefs",
        "inputSetRefs",
    ] {
        let start = source
            .find(&alloc::format!("<bpmn:{tag}>"))
            .ok_or(Failure::RoundTripMismatch)?;
        let close = alloc::format!("</bpmn:{tag}>");
        let end = source[start..]
            .find(&close)
            .ok_or(Failure::RoundTripMismatch)?;
        let mut changed = source.clone();
        changed.replace_range(start..start + end + close.len(), "");
        let (new, access) = super::inspect(changed.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        let report = comparison_report(&p, &new)?;
        assert_eq!(report.count(flow_review::ChangeKind::TaskIo), 1);
        let text = alloc::format!("{}", report.without_layout());
        assert!(
            text.contains("任意 1件 \"field\"　実行中 1件 \"field\"　対応集合 1件 \"response\"")
        );
    }
    Ok(())
}

#[test]
fn task_io_rules_reject_wrong_set_direction_duplicates_and_order() -> Result<(), Failure> {
    let optional = "<bpmn:optionalInputRefs>field</bpmn:optionalInputRefs>";
    for rules in [
        IO_RULES.replace(optional, &optional.replace("field", "extra")),
        IO_RULES.replace(optional, &alloc::format!("{optional}{optional}")),
        IO_RULES.replace(
            ">result</bpmn:whileExecutingOutputRefs>",
            ">extra</bpmn:whileExecutingOutputRefs>",
        ),
        IO_RULES.replace(
            ">response</bpmn:outputSetRefs>",
            ">request</bpmn:outputSetRefs>",
        ),
        IO_RULES.replace(
            ">request</bpmn:inputSetRefs>",
            ">absent</bpmn:inputSetRefs>",
        ),
        IO_RULES.replace("optionalInputRefs", "optionalOutputRefs"),
        IO_RULES
            .replace("<bpmn:inputSetRefs>request</bpmn:inputSetRefs>", "")
            .replace(
                "<bpmn:optionalOutputRefs>",
                "<bpmn:inputSetRefs>request</bpmn:inputSetRefs><bpmn:optionalOutputRefs>",
            ),
    ] {
        let (p, access) = super::inspect(task_io_sample(&rules)?.as_bytes())?;
        assert!(
            matches!(access, crate::DocumentAccess::ReadOnly(_)),
            "{rules}"
        );
        assert!(p.task_io(&key("Task_1")?).is_none());
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn data_links_check_slots_and_owner() -> Result<(), Failure> {
    let sample = sample_file("fixtures/data-links.bpmn")?;
    let property = r#"<bpmn:property id="field" name="__targetRef_placeholder"/>"#;
    let slots = r#"<bpmn:ioSpecification><bpmn:dataInput id="field"/><bpmn:dataOutput id="result"/><bpmn:inputSet/><bpmn:outputSet/></bpmn:ioSpecification>"#;
    let valid = sample.replace(property, slots).replace(
        "<bpmn:targetRef>store",
        "<bpmn:sourceRef>result</bpmn:sourceRef><bpmn:targetRef>store",
    );
    assert_eq!(super::inspect(valid.as_bytes())?.0.data_links().len(), 2);
    let foreign=sample.replace(property,"")
        .replace("</bpmn:process>",&alloc::format!(r#"<bpmn:task id="B">{property}</bpmn:task></bpmn:process>"#))
        .replace("</bpmndi:BPMNPlane>",r#"<bpmndi:BPMNShape bpmnElement="B"><dc:Bounds x="20" y="360" width="100" height="80"/></bpmndi:BPMNShape></bpmndi:BPMNPlane>"#);
    for changed in [
        foreign,
        valid.replace(">field<", ">result<"),
        valid.replace(">result<", ">field<"),
    ] {
        let (p, _) = super::inspect(changed.as_bytes())?;
        assert_eq!(p.data_links().len(), 1);
        assert_eq!(p.limits().unsupported_diagram(), 1);
        assert!(p.is_review_only());
    }
    Ok(())
}

#[test]
fn data_links_do_not_guess_ambiguous_inputs() -> Result<(), Failure> {
    let sample = sample_file("fixtures/data-links.bpmn")?;
    for (a, b) in [
        (">form<", ">unknown<"),
        (">field<", ">missing<"),
        (
            "</bpmn:sourceRef>",
            "</bpmn:sourceRef><bpmn:sourceRef>store</bpmn:sourceRef>",
        ),
        (">form<", "><bpmn:other/>form<"),
        (">form<", ">form</bpmn:sourceRef><bpmn:sourceRef><"),
        (
            "</bpmn:dataInputAssociation>",
            "<bpmn:transformation/></bpmn:dataInputAssociation>",
        ),
        (
            "</bpmn:dataInputAssociation>",
            "<bpmn:assignment/></bpmn:dataInputAssociation>",
        ),
        (r#"sourceElement="form_di""#, r#"sourceElement="store_di""#),
        (r#"dataObjectRef="formData""#, r#"dataObjectRef="unknown""#),
    ] {
        let (p, _) = super::inspect(sample.replace(a, b).as_bytes())?;
        assert_eq!(p.data_links().len(), 1, "{b}");
        assert_eq!(p.data_links()[0].id, key("send")?);
        assert!(p.is_review_only());
    }
    Ok(())
}

#[test]
fn data_links_protect_scopes_and_routes() -> Result<(), Failure> {
    let sample = sample_file("fixtures/data-links.bpmn")?;
    let split=sample.replace("<bpmn:dataObject ",r#"</bpmn:process><bpmn:process id="Q"><bpmn:dataObject "#)
        .replace("<bpmn:process id=\"P\">",r#"<bpmn:collaboration id="C"><bpmn:participant id="X" processRef="P"/></bpmn:collaboration><bpmn:process id="P">"#)
        .replace(r#"bpmnElement="P""#,r#"bpmnElement="C""#)
        .replace("</bpmndi:BPMNPlane>",r#"<bpmndi:BPMNShape bpmnElement="X"><dc:Bounds x="10" y="10" width="500" height="300"/></bpmndi:BPMNShape></bpmndi:BPMNPlane>"#);
    let (p, _) = super::inspect(split.as_bytes())?;
    assert!(p.data_links().is_empty());
    assert_eq!(p.limits().unsupported_diagram(), 2);
    let bad = sample.replace(
        r#"<di:waypoint x="90" y="65"/><di:waypoint x="250" y="65"/>"#,
        "",
    );
    let duplicate = sample.replace(r#"bpmnElement="send""#, r#"bpmnElement="load""#);
    for (s, reason) in [
        (bad, XmlRejection::InvalidWaypoint),
        (duplicate, XmlRejection::DuplicateEdge),
    ] {
        assert!(matches!(super::inspect(s.as_bytes()),Err(Failure::Xml(e)) if *e.reason()==reason));
    }
    Ok(())
}

#[test]
fn association_review_preserves_only_supported_connections() -> Result<(), Failure> {
    let input = association_sample()?;
    for kind in [
        "association",
        "dataInputAssociation",
        "dataOutputAssociation",
    ] {
        let sample = input.replace("bpmn:association", &alloc::format!("bpmn:{kind}"));
        let (p, access) = super::inspect(sample.as_bytes())?;
        assert_eq!(
            access,
            crate::DocumentAccess::ReadOnly(crate::ImportLimit::Diagram)
        );
        assert_eq!(p.limits().unsupported_diagram(), 1);
        assert_eq!((p.nodes().len(), p.flows().len()), (7, 7));
        assert!(p.is_review_only());
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
        assert_eq!(
            read_bpmn(sample.as_bytes()),
            Err(Failure::UnsupportedFormat)
        );
    }
    Ok(())
}

#[test]
fn association_review_rejects_wrong_targets_duplicates_and_bad_routes() -> Result<(), Failure> {
    let input = association_sample()?;
    for (wire, reason) in [
        (
            RELATED.replace("link", "unknown"),
            XmlRejection::InvalidEdge,
        ),
        (RELATED.replace("link", "note"), XmlRejection::InvalidEdge),
        (RELATED.replace("link", "Task_3"), XmlRejection::InvalidEdge),
        (
            RELATED.replace("<di:waypoint x=\"3\" y=\"5\"/>", ""),
            XmlRejection::InvalidWaypoint,
        ),
        (
            RELATED.replace("x=\"3\"", "x=\"NaN\""),
            XmlRejection::InvalidWaypoint,
        ),
        (RELATED.repeat(2), XmlRejection::DuplicateEdge),
    ] {
        let changed = input.replace(RELATED, &wire);
        assert!(
            matches!(super::inspect(changed.as_bytes()), Err(Failure::Xml(e)) if *e.reason()==reason)
        );
    }
    Ok(())
}

#[test]
fn bad_references_keep_positions_and_reasons() -> Result<(), Failure> {
    let text = xml(&purchase()?)?;
    for (from, to, reason) in [
        (
            "targetRef=\"申請\"",
            "targetRef=\"不明\"",
            XmlRejection::InvalidTarget,
        ),
        (
            "sourceRef=\"開始\"",
            "sourceRef=\"終了\"",
            XmlRejection::InvalidSource,
        ),
        ("id=\"承認\"", "id=\"申請\"", XmlRejection::DuplicateId),
        (
            "default=\"D\"",
            "default=\"E\"",
            XmlRejection::InvalidDefault,
        ),
        ("outgoing>D<", "outgoing>C<", XmlRejection::InvalidOutgoing),
        (
            "bpmnElement=\"申請\"",
            "bpmnElement=\"未知\"",
            XmlRejection::InvalidShape,
        ),
        (
            "bpmnElement=\"C\"",
            "bpmnElement=\"未知\"",
            XmlRejection::InvalidEdge,
        ),
    ] {
        let altered = text.replacen(from, to, 1);
        assert!(
            matches!(read_bpmn(altered.as_bytes()),Err(Failure::Xml(error)) if error.reason()==&reason && error.line()>1 && error.column()>0),
            "{from}"
        );
    }
    Ok(())
}

#[test]
fn output_rejects_dangling_and_unrepresentable_data() -> Result<(), Failure> {
    let p = purchase()?;
    let f = SequenceFlow::new(
        key("F")?,
        FlowSource::Node(key("申請")?),
        key("無効")?,
        None,
    );
    let invalid =
        |flow| Process::new(p.id().cloned(), None, vec![flow]).with_nodes(p.nodes().to_vec());
    assert_eq!(
        write_bpmn(&invalid(f.clone())),
        Err(Failure::MissingDiagram)
    );
    let layout = p.flows()[0].layout().ok_or(Failure::MissingDiagram)?;
    assert!(
        matches!(write_bpmn(&invalid(f.with_layout(layout.clone()))),Err(Failure::Xml(e)) if e.reason()==&XmlRejection::InvalidTarget)
    );
    for name in ["FlowDI_Plane", "p:other", "0bad", "bad&name"] {
        assert_eq!(
            write_bpmn(&Process::new(Some(key(name)?), None, vec![])),
            Err(Failure::InvalidId)
        );
    }
    let bad = p
        .renamed(&key("承認")?, Some("x\0y"))
        .map_err(Failure::Edit)?;
    assert_eq!(write_bpmn(&bad), Err(Failure::InvalidText));
    let long = p
        .renamed(
            &key("承認")?,
            Some(&"x".repeat(crate::xml_boundary::VALUE + 1)),
        )
        .map_err(Failure::Edit)?;
    assert_eq!(write_bpmn(&long), Err(Failure::TooLarge));
    Ok(())
}

#[test]
fn invalid_drafts_cannot_bypass_edit_rules() -> Result<(), Failure> {
    let p = blank()?.with_nodes(vec![FlowNode::new(
        key("task")?,
        NodeKind::Task,
        Some("　".into()),
    )]);
    assert_eq!(
        write_bpmn(&p),
        Err(Failure::Edit(DiagramRejection::TaskNameRequired))
    );
    let t = xml(&purchase()?)?;
    let both = t.replace("default=\"D\"", "default=\"C\"");
    assert_eq!(
        read_bpmn(both.as_bytes()),
        Err(Failure::Edit(DiagramRejection::InvalidCondition))
    );
    Ok(())
}

#[test]
fn message_tasks_preserve_scope_type_and_defaults() -> Result<(), Failure> {
    let text = sample_file("fixtures/message-tasks.bpmn")?
        .replace(
            "<bpmn:definitions ",
            r#"<bpmn:definitions xmlns:m="urn:example:tasks" "#,
        )
        .replace(
            r#"messageRef="Reply""#,
            r#"messageRef="m:Reply" instantiate="0" isForCompensation="0""#,
        )
        .replace(r#" name="受領を通知""#, "");
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p.nodes()[2].kind(), NodeKind::ReceiveTask);
    assert_eq!(p.nodes()[2].message_ref(), Some(&key("Reply")?));
    assert!(p.nodes()[2].explicit_non_start());
    assert_eq!(p.nodes()[4].kind(), NodeKind::SendTask);
    assert_eq!(p.nodes()[4].message_ref(), Some(&key("Receipt")?));
    assert_eq!(p.nodes()[4].name(), None);
    let edit = p
        .renamed(&key("Send")?, Some("通知"))
        .map_err(Failure::Edit)?;
    let saved = xml(&edit)?;
    assert!(saved.contains("instantiate=\"false\"") && !saved.contains("messageEventDefinition"));
    assert_eq!(read_bpmn(saved.as_bytes())?, edit);
    Ok(())
}

#[test]
fn message_tasks_branch_connections() -> Result<(), Failure> {
    let text = sample_file("fixtures/message-tasks.bpmn")?;
    let (p, _access) = super::inspect(text.as_bytes())?;
    assert_eq!(
        p.with_connection(key("Extra")?, &key("Start_1")?, &key("Receive")?),
        Err(DiagramRejection::InvalidTarget)
    );
    assert_eq!(
        p.reconnected(&key("Flow_3")?, &key("Gateway_1")?, &key("Send")?),
        Err(DiagramRejection::InvalidTarget)
    );
    Ok(())
}

#[test]
fn message_tasks_incompatible_branches_and_refs() -> Result<(), Failure> {
    let text = sample_file("fixtures/message-tasks.bpmn")?;
    let before = text
        .split_once("<bpmn:timerEventDefinition")
        .ok_or(Failure::ReviewOnly)?
        .0;
    let after = text
        .split_once("</bpmn:timerEventDefinition>")
        .ok_or(Failure::ReviewOnly)?
        .1;
    for changed in [
        alloc::format!("{before}<bpmn:messageEventDefinition/>{after}"),
        text.replace("receiveTask", "sendTask"),
        text.replace(
            "<bpmn:receiveTask ",
            r#"<bpmn:receiveTask instantiate="true" "#,
        ),
        text.replace(
            "<bpmn:sendTask ",
            r#"<bpmn:sendTask operationRef="Service" "#,
        ),
        text.replace(
            "<bpmn:sendTask ",
            r#"<bpmn:sendTask implementation="webService" "#,
        ),
        text.replace(r#"messageRef="Receipt""#, r#"messageRef="Receive""#),
        text.replace(r#"messageRef="Reply""#, r#"messageRef="Missing""#),
        text.replace(r#"messageRef="Reply""#, r#"messageRef="""#),
    ] {
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert!(
            matches!(access, crate::DocumentAccess::ReadOnly(_)),
            "{changed}"
        );
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn message_tasks_pool_direction() -> Result<(), Failure> {
    let text = sample_file("fixtures/message-events.bpmn")?
        .replace("userTask", "receiveTask")
        .replace("serviceTask", "sendTask")
        .replace(r#"targetRef="Start_1""#, r#"targetRef="Task_1""#)
        .replace(r#"sourceRef="End_1""#, r#"sourceRef="Task_2""#);
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let flow = key("Flow_4")?;
    let pool = key("Pool_2")?;
    assert!(p.reconnected(&flow, &key("Task_1")?, &pool).is_err());
    assert!(p.reconnected(&flow, &pool, &key("Task_2")?).is_err());
    let edit = p
        .reconnected(&flow, &pool, &key("Task_1")?)
        .map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&edit)?)?, edit);
    Ok(())
}

fn sequence_attributes_sample() -> Result<String, Failure> {
    Ok(sample_file("fixtures/inclusive.bpmn")?
        .replace(
            r#"id="Flow_2" sourceRef"#,
            r#"id="Flow_2" isImmediate="1" sourceRef"#,
        )
        .replace(
            r#"id="Flow_3" sourceRef"#,
            r#"id="Flow_3" isImmediate="0" sourceRef"#,
        )
        .replace(
            "<bpmn:conditionExpression>mail",
            r#"<bpmn:conditionExpression id="Task_9">mail"#,
        ))
}

#[test]
fn sequence_attributes_edit_and_delete() -> Result<(), Failure> {
    let text = sequence_attributes_sample()?;
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p.flows()[0].immediate(), None);
    assert_eq!(p.flows()[1].immediate(), Some(true));
    assert_eq!(p.flows()[2].immediate(), Some(false));
    let expr = flow_domain::Expression::new("new".into(), Some("urn:test".into()));
    let flow = key("Flow_2")?;
    let changed = p.with_condition(&flow, Some(expr)).map_err(Failure::Edit)?;
    assert_eq!(changed.flows()[1].condition_id(), Some(&key("Task_9")?));
    assert_eq!(read_bpmn(&write_bpmn(&changed)?)?, changed);
    let removed = changed.with_condition(&flow, None).map_err(Failure::Edit)?;
    assert_eq!(removed.flows()[1].condition_id(), None);
    assert_eq!(removed.flows()[1].immediate(), Some(true));
    assert_eq!(read_bpmn(&write_bpmn(&removed)?)?, removed);
    Ok(())
}

#[test]
fn sequence_attributes_conflicts_and_bad_boolean() -> Result<(), Failure> {
    let text = sequence_attributes_sample()?;
    let duplicate = text.replace("Task_9", "Gateway_1");
    assert!(super::inspect(duplicate.as_bytes()).is_err());
    let messages = sample_file("fixtures/messages.bpmn")?;
    for changed in [
        text.replace("isImmediate=\"1\"", "isImmediate=\"yes\""),
        text.replace("isImmediate=\"1\"", "isImmediate=\"TRUE\""),
        messages.replace(
            "<bpmn:messageFlow ",
            r#"<bpmn:messageFlow isImmediate="false" "#,
        ),
    ] {
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

fn activity_split(kind: &str) -> Result<String, Failure> {
    Ok(sample_file("fixtures/inclusive.bpmn")?
        .replace(
            r#"<bpmn:inclusiveGateway id="Gateway_1" gatewayDirection="Diverging""#,
            &alloc::format!(r#"<bpmn:{kind} id="Gateway_1" name="通知""#),
        )
        .replace(
            "</bpmn:inclusiveGateway>",
            &alloc::format!("</bpmn:{kind}>"),
        ))
}

#[test]
fn activity_default_round_trip_role_and_order() -> Result<(), Failure> {
    for kind in [
        "task",
        "serviceTask",
        "userTask",
        "manualTask",
        "businessRuleTask",
        "scriptTask",
        "sendTask",
        "receiveTask",
        "subProcess",
    ] {
        let xml = activity_split(kind)?;
        let (p, access) = super::inspect(xml.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import, "{kind}");
        verify_activity_default(p)?;
    }
    Ok(())
}

fn verify_activity_default(p: Process) -> Result<(), Failure> {
    let source = key("Gateway_1")?;
    let default = key("Flow_6")?;
    assert!(p.flows()[5].is_default());
    assert_eq!(
        p.outgoing_refs(&source),
        &[key("Flow_3")?, key("Flow_2")?, default.clone()]
    );
    assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    let clear = p.with_default_flow(&source, None).map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&clear)?)?, clear);
    let report = comparison_report(&clear, &p)?;
    assert_eq!(report.count(flow_review::ChangeKind::DefaultBranch), 1);
    assert_eq!(report.changes().count(), 1);
    assert!(alloc::format!("{report}").contains("既定以外"));
    let reset = clear
        .with_default_flow(&source, Some(&default))
        .map_err(Failure::Edit)?;
    assert_eq!(reset, p);
    assert_eq!(
        p.with_default_flow(&source, Some(&key("Flow_2")?)),
        Err(DiagramRejection::InvalidDefault)
    );
    Ok(())
}

#[test]
fn activity_default_call_preserves_local_reference_and_protects_external_process()
-> Result<(), Failure> {
    for (file, can_edit) in [
        ("fixtures/global-calls.bpmn", true),
        ("fixtures/calls.bpmn", false),
    ] {
        let xml = sample_file(file)?.replace(
            r#"id="Confirm" calledElement"#,
            r#"id="Confirm" default="Verify" calledElement"#,
        );
        let (p, access) = super::inspect(xml.as_bytes())?;
        assert!(
            p.flows()
                .iter()
                .any(|f| f.id().as_str() == "Verify" && f.is_default())
        );
        if can_edit {
            assert_eq!(access, crate::DocumentAccess::Import);
            assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
        } else {
            assert_eq!(
                access,
                crate::DocumentAccess::ReadOnly(crate::ImportLimit::Structure)
            );
            assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
        }
    }
    Ok(())
}

#[test]
fn activity_default_rejects_foreign_unknown_message_and_condition() -> Result<(), Failure> {
    let xml = activity_split("task")?;
    for invalid in ["Flow_4", "Unknown", "Flow_1", ""] {
        let bad = xml.replace(
            r#"default="Flow_6""#,
            &alloc::format!(r#"default="{invalid}""#),
        );
        assert!(super::inspect(bad.as_bytes()).is_err(), "{invalid}");
    }
    let message = sample_file("fixtures/partners.bpmn")?
        .replace(r#"id="Send""#, r#"id="Send" default="Report""#);
    assert!(super::inspect(message.as_bytes()).is_err());
    let conflict = xml.replace(r#"default="Flow_6""#, r#"default="Flow_2""#);
    let (p, access) = super::inspect(conflict.as_bytes())?;
    assert_eq!(
        access,
        crate::DocumentAccess::ReadOnly(crate::ImportLimit::EditRules)
    );
    assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    Ok(())
}

#[test]
fn collaboration_gateway_round_trip_keeps_scope_and_branch_order() -> Result<(), Failure> {
    let input = partner_gateway("fixtures/inclusive.bpmn")?;
    let parallel = partner_gateway("fixtures/parallel-shipping.bpmn")?;
    for src in [
        &input,
        &input.replace("inclusiveGateway", "exclusiveGateway"),
        &parallel,
    ] {
        let (p, access) = super::inspect(src.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        assert!(p.names_only());
        let renamed = p
            .renamed(&key("Gateway_1")?, Some("処理"))
            .map_err(Failure::Edit)?;
        let copy = read_bpmn(&write_bpmn(&renamed)?)?;
        assert_eq!(copy, renamed);
        let report = comparison_report(&p, &copy)?;
        assert_eq!(report.changes().count(), 1);
        assert_eq!(report.count(flow_review::ChangeKind::Name), 1);
    }
    Ok(())
}

fn partner_gateway(path: &str) -> Result<String, Failure> {
    let input = sample_file(path)?;
    Ok(input
        .replace(
            "  <bpmn:process ",
            r#"  <bpmn:collaboration id="Trade">
    <bpmn:participant id="Office" name="受付" processRef="Process_1"/>
    <bpmn:participant id="Partner" name="取引先" processRef="Remote"/>
    <bpmn:messageFlow id="Dispatch" name="連絡" sourceRef="Office" targetRef="Partner"/>
  </bpmn:collaboration>
  <bpmn:process id="Remote" isExecutable="false"/>
  <bpmn:process "#,
        )
        .replace(
            r#"bpmnElement="Process_1">"#,
            r#"bpmnElement="Trade">
      <bpmndi:BPMNShape id="OfficeShape" bpmnElement="Office" isHorizontal="true">
        <dc:Bounds x="0" y="0" width="930" height="400"/>
      </bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="PartnerShape" bpmnElement="Partner" isHorizontal="true">
        <dc:Bounds x="0" y="500" width="930" height="100"/>
      </bpmndi:BPMNShape>
      <bpmndi:BPMNEdge id="MessageEdge" bpmnElement="Dispatch">
        <di:waypoint x="480" y="400"/>
        <di:waypoint x="480" y="500"/>
      </bpmndi:BPMNEdge>"#,
        ))
}

#[test]
fn collaboration_gateway_guards_bad_direction_default_and_order() -> Result<(), Failure> {
    let src = partner_gateway("fixtures/inclusive.bpmn")?;
    for sample in [
        src.replace("Diverging", "Converging"),
        src.replace(r#"default="Flow_6""#, r#"default="Dispatch""#),
        src.replace(">Flow_2</bpmn:outgoing>", ">Flow_3</bpmn:outgoing>"),
        src.replace(r#"sourceRef="Office""#, r#"sourceRef="Gateway_1""#),
    ] {
        assert_ne!(src, sample);
        if let Ok((p, access)) = super::inspect(sample.as_bytes()) {
            assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
            assert!(write_bpmn(&p).is_err());
        }
    }
    Ok(())
}

#[test]
fn inclusive_gateway_preserves_independent_orders() -> Result<(), Failure> {
    use flow_domain::FlowSource;
    let text = sample_file("fixtures/inclusive.bpmn")?;
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p.nodes()[1].kind(), NodeKind::Inclusive);
    assert_eq!(p.nodes()[5].kind(), NodeKind::Inclusive);
    assert!(matches!(p.flows()[1].origin(),
        FlowSource::Branch { document, outgoing:Some(rank), .. } if document.get()==1 && rank.get()==2
    ));
    assert!(p.flows()[5].is_default());
    assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    Ok(())
}

#[test]
fn inclusive_gateway_default_condition_and_order_edit() -> Result<(), Failure> {
    let text = sample_file("fixtures/inclusive.bpmn")?;
    let (p, _access) = super::inspect(text.as_bytes())?;
    let gateway = key("Gateway_1")?;
    let next = key("Flow_2")?;
    let order = [next.clone(), key("Flow_6")?, key("Flow_3")?];
    assert_eq!(
        p.with_default_flow(&gateway, Some(&next)),
        Err(DiagramRejection::InvalidDefault)
    );
    assert_eq!(
        p.with_outgoing(&gateway, &order[1..]),
        Err(DiagramRejection::InvalidOutgoing)
    );
    let edit = p
        .with_condition(&next, None)
        .and_then(|p| p.with_default_flow(&gateway, Some(&next)))
        .and_then(|p| p.with_outgoing(&gateway, &order))
        .map_err(Failure::Edit)?;
    assert!(edit.flows()[1].is_default() && !edit.flows()[5].is_default());
    assert_eq!(read_bpmn(&write_bpmn(&edit)?)?, edit);
    Ok(())
}

#[test]
fn inclusive_gateway_rejects_bad_default_duplicate_and_unmodeled_attribute() -> Result<(), Failure>
{
    let text = sample_file("fixtures/inclusive.bpmn")?;
    for changed in [
        text.replace(r#"default="Flow_6""#, r#"default="Flow_8""#),
        text.replace(">Flow_3<", ">Flow_2<"),
    ] {
        assert!(super::inspect(changed.as_bytes()).is_err());
    }
    let attr = text.replace(
        "<bpmn:inclusiveGateway ",
        r#"<bpmn:inclusiveGateway other="1" "#,
    );
    let (p, access) = super::inspect(attr.as_bytes())?;
    assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
    assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    Ok(())
}

#[test]
fn boundary_event_hosts_types_and_protection() -> Result<(), Failure> {
    use flow_domain::BoundaryEvent as B;
    let text = sample_file("fixtures/boundary.bpmn")?;
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let message = &p.nodes()[2];
    let timer = &p.nodes()[3];
    assert_eq!(message.kind(), NodeKind::Boundary(B::Message));
    assert_eq!(
        message.attachment().map(|a| a.activity.as_str()),
        Some("Host")
    );
    assert!(message.non_interrupting() && !timer.non_interrupting());
    assert_eq!(timer.kind(), NodeKind::Boundary(B::Timer));
    assert_eq!(
        timer.event_expression().map(|t| t.text.as_str()),
        Some("P1D")
    );
    assert_eq!(p.flows()[2].source(), message.id());
    assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    Ok(())
}

fn escalation_example() -> Result<alloc::string::String, Failure> {
    Ok(sample_file("fixtures/boundary.bpmn")?
        .replace("<bpmn:definitions ", r#"<bpmn:definitions xmlns:m="urn:example:boundary" "#)
        .replace("<bpmn:process ",r#"<bpmn:escalation id="Before"/><bpmn:message id="Wrong"/><bpmn:process "#)
        .replace("messageEventDefinition",r#"escalationEventDefinition escalationRef="m:After""#)
        .replace("</bpmn:process>",r#"</bpmn:process><bpmn:escalation id="After" name="要確認 &amp; 担当" escalationCode="E-02"/>"#))
}

#[test]
fn error_event_targets_after_edit() -> Result<(), Failure> {
    let text = sample_file("fixtures/error-events.bpmn")?
        .replace(
            "<bpmn:definitions ",
            r#"<bpmn:definitions xmlns:m="urn:example:boundary" "#,
        )
        .replace(r#"errorRef="Task_1""#, r#"errorRef="m:Task_1""#);
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p.root_definitions().1.len(), 1);
    assert_eq!(
        p.nodes()[2].kind(),
        NodeKind::Boundary(flow_domain::BoundaryEvent::Error)
    );
    assert_eq!(p.nodes()[4].kind(), NodeKind::ErrorEnd);
    let target = key("Task_1")?;
    for n in [&p.nodes()[2], &p.nodes()[4]] {
        assert_eq!(n.error_ref(), Some(&target));
        assert_eq!(
            (n.message_ref(), n.signal_ref(), n.escalation_ref()),
            (None, None, None)
        );
    }
    Ok(())
}

#[test]
fn error_event_code_after_rename() -> Result<(), Failure> {
    let text = sample_file("fixtures/error-events.bpmn")?;
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let changed = p
        .renamed(&key("End_1")?, Some("例外"))
        .map_err(Failure::Edit)?;
    let bytes = write_bpmn(&changed)?;
    let saved = core::str::from_utf8(&bytes).map_err(|_| Failure::InvalidText)?;
    assert_eq!(saved.matches(r#"errorRef="Task_1""#).count(), 2);
    assert!(saved.contains(r#"name="委託先 &amp; 受付" errorCode="E-504""#));
    assert_eq!(read_bpmn(&bytes)?, changed);
    Ok(())
}

#[test]
fn error_event_without_reference_keeps_interrupting_boundary() -> Result<(), Failure> {
    let text = sample_file("fixtures/error-events.bpmn")?
        .replace(r#" errorRef="Task_1""#, "")
        .replace(r#" errorCode="E-504""#, "")
        .replace(r#"id="Receive""#, r#"id="Receive" cancelActivity="true""#);
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert!(p.nodes()[2].error_ref().is_none());
    assert!(p.nodes()[4].error_ref().is_none());
    assert!(!p.nodes()[2].non_interrupting());
    assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    Ok(())
}

#[test]
fn error_event_rejects_invalid_attachments_and_references() -> Result<(), Failure> {
    let text = sample_file("fixtures/error-events.bpmn")?;
    for changed in [
        text.replace(r#"id="Receive""#, r#"id="Receive" cancelActivity="false""#),
        text.replace(r#"errorRef="Task_1""#, r#"errorRef="Host""#),
        text.replace(r#"errorRef="Task_1""#, r#"errorRef="Missing""#),
        text.replace(r#"error id="Task_1""#, r#"escalation id="Task_1""#)
            .replace("errorCode", "escalationCode"),
        text.replace("errorCode=", r#"structureRef="Type" errorCode="#),
        text.replace("errorRef=", r#"messageRef="Task_1" errorRef="#),
        text.replace(
            "<bpmn:definitions ",
            r#"<bpmn:definitions xmlns:m="urn:other" "#,
        )
        .replace(r#"errorRef="Task_1""#, r#"errorRef="m:Task_1""#),
        text.replace(
            r#"id="Start_1"/>"#,
            r#"id="Start_1"><bpmn:errorEventDefinition/></bpmn:startEvent>"#,
        ),
    ] {
        assert_ne!(text, changed);
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn signal_events_roundtrip_after_rename() -> Result<(), Failure> {
    let text = sample_file("fixtures/signal.bpmn")?
        .replace(
            "<bpmn:definitions ",
            r#"<bpmn:definitions xmlns:m="urn:example:shipping" "#,
        )
        .replace(r#"signalRef="Next""#, r#"signalRef="m:Next""#);
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p.signal_ids().count(), 2);
    assert_eq!(p.root_definitions().0.len(), 1);
    assert_eq!(p.root_definitions().1.len(), 1);
    assert_eq!(p.nodes()[1].signal_ref(), Some(&key("Next")?));
    assert_eq!(p.nodes()[6].signal_ref(), Some(&key("Task_2")?));
    let changed = p
        .renamed(&key("Send")?, Some("通知"))
        .map_err(Failure::Edit)?;
    let bytes = write_bpmn(&changed)?;
    let saved = core::str::from_utf8(&bytes).map_err(|_| Failure::InvalidText)?;
    assert_eq!(saved.matches(r#"signalRef="Next""#).count(), 3);
    assert!(saved.contains("依頼 &amp; 変更"));
    assert_eq!(read_bpmn(&bytes)?, changed);
    Ok(())
}

#[test]
fn signal_event_connections_are_not_message_routes() -> Result<(), Failure> {
    use flow_domain::IntermediateEvent as E;
    let text = sample_file("fixtures/signal.bpmn")?;
    let (p, _access) = super::inspect(text.as_bytes())?;
    for (i, kind) in [
        (0, NodeKind::SignalStart),
        (1, NodeKind::Intermediate(E::SignalCatch)),
        (3, NodeKind::Intermediate(E::SignalThrow)),
        (5, NodeKind::SignalEnd),
        (6, NodeKind::Boundary(flow_domain::BoundaryEvent::Signal)),
    ] {
        let node = &p.nodes()[i];
        assert_eq!(node.kind(), kind);
        assert!(kind.is_signal());
        assert_eq!(kind.is_throwing(), i == 3 || i == 5);
        assert_eq!(kind.can_start_flow(), i != 5);
        assert_eq!(kind.can_end_flow(), i != 0 && i != 6);
        assert!(node.message_ref().is_none() && node.escalation_ref().is_none());
        assert!(!kind.message_to(NodeKind::Pool) && !NodeKind::Pool.message_to(kind));
    }
    Ok(())
}

#[test]
fn signal_event_protects_missing_and_wrong_targets() -> Result<(), Failure> {
    let text = sample_file("fixtures/signal.bpmn")?;
    for changed in [
        text.replace(r#"signalRef="Next""#, r#"signalRef="Task_3""#),
        text.replace(r#"signalRef="Next""#, r#"signalRef="Absent""#),
        text.replace(r#"signalRef="Next""#, r#"signalRef="""#),
        text.replace(r#"signal id="Next""#, r#"message id="Next""#),
        text.replace("<bpmn:signal ", r#"<bpmn:signal structureRef="Task_3" "#),
        text.replace("signalRef=", r#"messageRef="Task_2" signalRef="#),
        text.replace(
            "<bpmn:definitions ",
            r#"<bpmn:definitions xmlns:m="urn:foreign" "#,
        )
        .replace(r#"signalRef="Next""#, r#"signalRef="m:Next""#),
    ] {
        assert_ne!(text, changed);
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    assert!(super::inspect(text.replace(r#"id="Next""#, r#"id="Task_2""#).as_bytes()).is_err());
    Ok(())
}

#[test]
fn signal_event_gateway_accepts_signal_and_message_waits() -> Result<(), Failure> {
    let text = sample_file("fixtures/event-gateway.bpmn")?;
    let begin = text
        .find("<bpmn:timerEventDefinition")
        .ok_or(Failure::InvalidText)?;
    let end = text
        .find("</bpmn:timerEventDefinition>")
        .ok_or(Failure::InvalidText)?
        + "</bpmn:timerEventDefinition>".len();
    let mut changed = text.clone();
    changed.replace_range(begin..end, "<bpmn:signalEventDefinition/>");
    let (p, access) = super::inspect(changed.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert!(p.nodes()[3].kind().is_signal());
    assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    assert!(
        p.with_connection(key("Bad")?, &key("Start_1")?, &key("Deadline")?)
            .is_err()
    );
    Ok(())
}

#[test]
fn signal_event_anonymous_catch_and_boundary_are_editable() -> Result<(), Failure> {
    let boundary = sample_file("fixtures/boundary.bpmn")?
        .replace("messageEventDefinition", "signalEventDefinition");
    let catch = sample_file("fixtures/intermediate.bpmn")?.replace(
        r#"<bpmn:messageEventDefinition id="Task_1"/>"#,
        "<bpmn:signalEventDefinition/>",
    );
    for (text, i) in [(boundary, 2), (catch, 1)] {
        let (p, access) = super::inspect(text.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        assert!(p.nodes()[i].kind().is_signal());
        assert_eq!(p.nodes()[i].signal_ref(), None);
        assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    }
    Ok(())
}

#[test]
fn escalation_throw_kinds_roundtrip_after_rename() -> Result<(), Failure> {
    let text = sample_file("fixtures/escalation.bpmn")?;
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    for (index, event, definition) in [
        (
            3,
            NodeKind::Intermediate(flow_domain::IntermediateEvent::EscalationThrow),
            "Raise",
        ),
        (5, NodeKind::EscalationEnd, "Finish"),
    ] {
        let node = &p.nodes()[index];
        assert_eq!(node.kind(), event);
        assert!(event.is_escalation() && event.is_throwing() && event.can_end_flow());
        assert_eq!(event.can_start_flow(), index == 3);
        assert!(!event.message_to(NodeKind::Pool));
        assert_eq!(node.event_id(), Some(&key(definition)?));
        assert_eq!(node.escalation_ref(), Some(&key("Attention")?));
    }
    let changed = p
        .renamed(&key("Send")?, Some("報告"))
        .map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&changed)?)?, changed);
    Ok(())
}

#[test]
fn escalation_throw_without_reference_roundtrips() -> Result<(), Failure> {
    let text = sample_file("fixtures/escalation.bpmn")?;
    let anonymous = text.replace(r#" escalationRef="Attention""#, "");
    let (p, access) = super::inspect(anonymous.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert!(p.nodes()[3].escalation_ref().is_none());
    assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    Ok(())
}

#[test]
fn escalation_throw_rejects_catch_start_and_multiple_definitions() -> Result<(), Failure> {
    let text = sample_file("fixtures/escalation.bpmn")?;
    for changed in [
        text.replace("messageEventDefinition", "escalationEventDefinition"),
        text.replace(
            "</bpmn:startEvent>",
            "<bpmn:escalationEventDefinition/></bpmn:startEvent>",
        ),
        text.replace(
            "</bpmn:endEvent>",
            "<bpmn:terminateEventDefinition/></bpmn:endEvent>",
        ),
        text.replace(
            "</bpmn:intermediateThrowEvent>",
            "<bpmn:escalationEventDefinition/></bpmn:intermediateThrowEvent>",
        ),
    ] {
        assert_ne!(text, changed);
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn escalation_refs_follow_host_after_edit() -> Result<(), Failure> {
    let (p, access) = super::inspect(escalation_example()?.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p.nodes()[2].escalation_ref(), Some(&key("After")?));
    assert_eq!(p.nodes()[2].message_ref(), None);
    assert_eq!(p.root_definitions().0.len(), 2);
    assert_eq!(p.root_definitions().1.len(), 1);
    let moved = p.moved(&key("Host")?, 148., 176.).map_err(Failure::Edit)?;
    let bytes = write_bpmn(&moved)?;
    let saved = core::str::from_utf8(&bytes).map_err(|_| Failure::InvalidText)?;
    assert!(saved.contains(r#"escalationRef="After""#));
    assert!(saved.contains(r#"name="要確認 &amp; 担当" escalationCode="E-02""#));
    assert_eq!(read_bpmn(&bytes)?, moved);
    Ok(())
}

#[test]
fn escalation_refs_protect_invalid_targets_and_payloads() -> Result<(), Failure> {
    let text = escalation_example()?;
    for changed in [
        text.replace(
            r#"xmlns:m="urn:example:boundary""#,
            r#"xmlns:m="urn:foreign""#,
        ),
        text.replace("m:After", "Missing"),
        text.replace("m:After", "Host"),
        text.replace("m:After", "Wrong"),
        text.replace("m:After", ""),
        text.replace("escalationCode=", r#"structureRef="Wrong" escalationCode="#),
        text.replace("escalationRef=", r#"messageRef="Wrong" escalationRef="#),
        text.replace(
            r#"id="Before"/>"#,
            r#"id="Before"><bpmn:documentation>x</bpmn:documentation></bpmn:escalation>"#,
        ),
    ] {
        assert_ne!(changed, text);
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    assert!(super::inspect(text.replace(r#"id="Before""#, r#"id="After""#).as_bytes()).is_err());
    Ok(())
}

#[test]
fn boundary_defaults_compare_effective_values_but_round_trip_presence() -> Result<(), Failure> {
    let source = sample_file("fixtures/boundary.bpmn")?;
    let (old, _) = super::inspect(source.as_bytes())?;
    for flags in [
        r#"cancelActivity="true""#,
        r#"parallelMultiple="false""#,
        r#"cancelActivity="1" parallelMultiple="0""#,
    ] {
        let declared = source.replace(
            r#"id="Deadline""#,
            &alloc::format!(r#"id="Deadline" {flags}"#),
        );
        let (new, access) = super::inspect(declared.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        assert_ne!(old, new);
        assert_eq!(read_bpmn(&write_bpmn(&new)?)?, new);
        assert_eq!(comparison_report(&old, &new)?.changes().count(), 0);
        assert_eq!(comparison_report(&new, &old)?.changes().count(), 0);
    }
    assert_eq!(read_bpmn(&write_bpmn(&old)?)?, old);
    Ok(())
}

#[test]
fn boundary_defaults_do_not_hide_trigger_changes_or_invent_reasons() -> Result<(), Failure> {
    let source = sample_file("fixtures/boundary.bpmn")?;
    let (old, _) = super::inspect(source.as_bytes())?;
    let changed = source.replace("P1D", "P2D").replace(
        r#"id="Deadline""#,
        r#"id="Deadline" cancelActivity="true" parallelMultiple="false""#,
    );
    let (new, _) = super::inspect(changed.as_bytes())?;
    let report = comparison_report(&old, &new)?;
    assert_eq!(report.pending_count(), 1);
    let text = alloc::format!("{report}");
    assert!(text.contains("P1D") && text.contains("P2D"));
    assert!(!text.contains("境界イベントの取り付け先または指定が変わりました"));
    for changed in [
        source.replace(r#"cancelActivity="false""#, ""),
        source.replace(
            r#"id="Deadline""#,
            r#"id="Deadline" parallelMultiple="true""#,
        ),
    ] {
        let (new, _) = super::inspect(changed.as_bytes())?;
        let report = comparison_report(&old, &new)?;
        assert_eq!(report.pending_count(), 1);
        assert!(
            alloc::format!("{report}").contains("境界イベントの取り付け先または指定が変わりました")
        );
    }
    Ok(())
}

#[test]
fn boundary_event_qualified_host_and_escalation() -> Result<(), Failure> {
    let text = sample_file("fixtures/boundary.bpmn")?
        .replace(
            "<bpmn:definitions ",
            r#"<bpmn:definitions xmlns:m="urn:example:boundary" "#,
        )
        .replace(
            r#"attachedToRef="Host" cancelActivity="false""#,
            r#"attachedToRef="m:Host" cancelActivity="1" parallelMultiple="0""#,
        )
        .replace("messageEventDefinition", "escalationEventDefinition");
    let (p, _access) = super::inspect(text.as_bytes())?;
    let n = &p.nodes()[2];
    assert_eq!(
        n.kind(),
        NodeKind::Boundary(flow_domain::BoundaryEvent::Escalation)
    );
    assert_eq!(n.event_id(), Some(&key("Reply")?));
    assert_eq!(
        n.attachment().map(|a| (a.cancel, a.parallel)),
        Some((Some(true), Some(false)))
    );
    assert!(!n.non_interrupting());
    assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    Ok(())
}

#[test]
fn boundary_event_moves_with_host() -> Result<(), Failure> {
    let text = sample_file("fixtures/boundary.bpmn")?.replace(
        r#"x="241" y="138" width="36" height="36"/>"#,
        r#"x="241" y="138" width="36" height="36"/><bpmndi:BPMNLabel><dc:Bounds x="180" y="100" width="72" height="20"/></bpmndi:BPMNLabel>"#,
    );
    let (p, _access) = super::inspect(text.as_bytes())?;
    let host = key("Host")?;
    let receive = key("Receive")?;
    assert!(p.add_lane(key("Row")?, "担当").is_err());
    assert!(p.removed(&host).is_err());
    assert!(p.moved(&receive, 12., 12.).is_err());
    assert!(p.with_connection(key("Extra")?, &host, &receive).is_err());
    let moved = p.moved(&host, 148., 176.).map_err(Failure::Edit)?;
    assert_eq!(
        moved.nodes()[2].bounds().map(Bounds::center),
        Some((269., 176.))
    );
    assert_eq!(
        moved.nodes()[3].bounds().map(Bounds::center),
        Some((269., 264.))
    );
    assert_eq!(
        moved.nodes()[2].label_bounds().map(Bounds::center),
        Some((226., 130.))
    );
    let points = moved.flows()[2]
        .layout()
        .ok_or(Failure::MissingDiagram)?
        .points();
    assert_eq!((points[0].x(), points[0].y()), (269., 158.));
    assert_eq!(read_bpmn(&write_bpmn(&moved)?)?, moved);
    Ok(())
}

#[test]
fn boundary_lane_reopens_multiple_events_and_protects_members() -> Result<(), Failure> {
    let text = sample_file("fixtures/boundary.bpmn")?;
    let (source, _) = super::inspect(text.as_bytes())?;
    let host = key("Host")?;
    let row = key("Row")?;
    let second = key("Second")?;
    let p = source
        .moved(&host, 138., 50.)
        .and_then(|p| p.add_lane(row.clone(), "担当"))
        .and_then(|p| p.add_lane(second.clone(), "確認"))
        .map_err(Failure::Edit)?;
    let text = xml(&p)?;
    assert_eq!(read_bpmn(text.as_bytes())?, p);
    let moved = p.moved(&host, 138., 260.).map_err(Failure::Edit)?;
    assert!(
        moved
            .lane_refs(&second)
            .ends_with(&[host, key("Receive")?, key("Deadline")?])
    );
    assert_eq!(read_bpmn(&write_bpmn(&moved)?)?, moved);
    let report = comparison_report(&p, &moved)?;
    assert_eq!(report.count(flow_review::ChangeKind::Lane), 3);
    check_boundary_members(&text)
}

fn check_boundary_members(text: &str) -> Result<(), Failure> {
    let member = "<bpmn:flowNodeRef>Receive</bpmn:flowNodeRef>";
    assert!(text.contains(member));
    for changed in [
        text.replace(member, ""),
        text.replace(member, &member.repeat(2)),
        text.replace(member, "").replace(
            "<bpmn:flowNodeRef>End_2",
            &alloc::format!("{member}<bpmn:flowNodeRef>End_2"),
        ),
    ] {
        assert!(read_bpmn(changed.as_bytes()).is_err());
        if let Ok((doc, access)) = super::inspect(changed.as_bytes()) {
            assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
            assert!(write_bpmn(&doc).is_err());
        }
    }
    Ok(())
}

#[test]
fn boundary_event_deletes_cleanly() -> Result<(), Failure> {
    let text = sample_file("fixtures/boundary.bpmn")?;
    let (p, _access) = super::inspect(text.as_bytes())?;
    let host = key("Host")?;
    let removed = p.removed(&key("Receive")?).map_err(Failure::Edit)?;
    assert_eq!(removed.flows().len(), 3);
    assert!(removed.removed(&host).is_err());
    let clean = removed
        .removed(&key("Deadline")?)
        .and_then(|p| p.removed(&host))
        .map_err(Failure::Edit)?;
    assert!(clean.flows().is_empty());
    assert_eq!(read_bpmn(&write_bpmn(&clean)?)?, clean);
    Ok(())
}

#[test]
fn nested_boundary_keeps_local_host_and_scope() -> Result<(), Failure> {
    let input = sample_file("fixtures/subprocess.bpmn")?
        .replace("<bpmn:serviceTask ", r#"<bpmn:boundaryEvent id="Due" attachedToRef="Task_1"><bpmn:timerEventDefinition/></bpmn:boundaryEvent><bpmn:serviceTask "#)
        .replace("</bpmndi:BPMNPlane>", r#"<bpmndi:BPMNShape id="ShapeDue" bpmnElement="Due"><dc:Bounds x="276" y="190" width="36" height="36"/></bpmndi:BPMNShape></bpmndi:BPMNPlane>"#);
    let (p, access) = super::inspect(input.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert!(p.names_only());
    let q = p
        .renamed(&key("Task_1")?, Some("検品"))
        .map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&q)?)?, q);
    for bad in [
        input.replace(
            r#"attachedToRef="Task_1""#,
            r#"attachedToRef="SubProcess_1""#,
        ),
        input.replace(r#"x="276" y="190""#, r#"x="276" y="155""#),
        input.replace(r#"id="Due""#, r#"id="Due" parallelMultiple="true""#),
    ] {
        if let Ok((r, _)) = super::inspect(bad.as_bytes()) {
            assert_eq!(write_bpmn(&r), Err(Failure::ReviewOnly));
        }
    }
    Ok(())
}

#[test]
fn empty_lane_set_keeps_identity_and_yields_to_first_row() -> Result<(), Failure> {
    use flow_domain::Declaration;
    let sample = sample_file("fixtures/subprocess.bpmn")?;
    for attrs in ["", r#" id="Department" name="検品部""#] {
        let input = sample.replace(
            "<bpmn:startEvent id=\"Start_1\"",
            &alloc::format!("<bpmn:laneSet{attrs}/><bpmn:startEvent id=\"Start_1\""),
        );
        let (p, access) = super::inspect(input.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        assert!(p.lanes().is_empty());
        assert!(p.declares(Declaration::EmptyLaneSet));
        assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
        check_first_lane(&p)?;
    }
    Ok(())
}

fn check_first_lane(p: &Process) -> Result<(), Failure> {
    use flow_domain::Declaration;
    let q = p
        .add_lane(key("FirstRow")?, "担当")
        .map_err(Failure::Edit)?;
    assert!(!q.declares(Declaration::EmptyLaneSet));
    assert_eq!(q.lane_set_id(), p.lane_set_id());
    assert_eq!(q.lane_set_name(), p.lane_set_name());
    assert_eq!(xml(&q)?.matches("<bpmn:laneSet").count(), 1);
    assert_eq!(read_bpmn(&write_bpmn(&q)?)?, q);
    Ok(())
}

#[test]
fn empty_lane_set_protects_repeated_and_unsupported_input() -> Result<(), Failure> {
    let sample = sample_file("fixtures/subprocess.bpmn")?;
    for fragment in [
        "<bpmn:laneSet/><bpmn:laneSet/>",
        r#"<bpmn:laneSet unsupported="true"/>"#,
        "<bpmn:laneSet><bpmn:lane/></bpmn:laneSet>",
    ] {
        let input = sample.replacen(
            "<bpmn:startEvent ",
            &alloc::format!("{fragment}<bpmn:startEvent "),
            1,
        );
        let (p, _) = super::inspect(input.as_bytes())?;
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn boundary_event_on_subprocess_stays_outside_children() -> Result<(), Failure> {
    let input = sample_file("fixtures/boundary.bpmn")?
        .replace(
            r#"<bpmn:task id="Host" name="返答を確認"/>"#,
            r#"<bpmn:subProcess id="Host" name="返答を確認"></bpmn:subProcess>"#,
        )
        .replace(
            r#"bpmnElement="Host">"#,
            r#"bpmnElement="Host" isExpanded="false">"#,
        );
    let (p, _access) = super::inspect(input.as_bytes())?;
    assert!(p.nodes()[1].collapsed());
    let host = key("Host")?;
    let moved = p
        .moved(&host, 145., 160.)
        .and_then(|doc| doc.toggled(&host))
        .map_err(Failure::Edit)?;
    assert_eq!(
        moved.nodes()[2].bounds().map(Bounds::center),
        Some((266., 160.))
    );
    assert_eq!(moved.visible_nodes().count(), 7);
    assert_eq!(read_bpmn(&write_bpmn(&moved)?)?, moved);
    Ok(())
}

#[test]
fn boundary_event_protects_other_triggers_and_detached_shapes() -> Result<(), Failure> {
    let text = sample_file("fixtures/boundary.bpmn")?;
    for changed in [
        text.replace("messageEventDefinition", "compensateEventDefinition"),
        text.replace(
            r#"id="Reply"/>"#,
            r#"id="Reply"/><bpmn:timerEventDefinition/>"#,
        ),
        text.replace(r#"id="Reply"/>"#, r#"id="Reply" messageRef="Missing"/>"#),
        text.replace(r#"cancelActivity="false""#, r#"parallelMultiple="true""#),
        text.replace(r#"y="138""#, r#"y="60""#),
        text.replace(r#"<bpmn:messageEventDefinition id="Reply"/>"#, ""),
    ] {
        assert_ne!(changed, text);
        if let Ok((p, access)) = super::inspect(changed.as_bytes()) {
            assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
            assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
        }
    }
    Ok(())
}

#[test]
fn boundary_event_disallowed_on_gateway_receiver() -> Result<(), Failure> {
    let text=sample_file("fixtures/message-tasks.bpmn")?
        .replace("</bpmn:receiveTask>",r#"</bpmn:receiveTask><bpmn:boundaryEvent id="Extra" attachedToRef="Receive"><bpmn:timerEventDefinition/></bpmn:boundaryEvent>"#)
        .replacen("</bpmndi:BPMNShape>",r#"</bpmndi:BPMNShape><bpmndi:BPMNShape id="ExtraDI" bpmnElement="Extra"><dc:Bounds x="310" y="24" width="36" height="36"/></bpmndi:BPMNShape>"#,1);
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(
        access,
        crate::DocumentAccess::ReadOnly(crate::ImportLimit::EditRules)
    );
    assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    Ok(())
}

#[test]
fn boundary_event_rejects_wrong_attachment_and_incoming() -> Result<(), Failure> {
    let text = sample_file("fixtures/boundary.bpmn")?;
    for changed in [
        text.replace(" attachedToRef=\"Host\"", ""),
        text.replace("attachedToRef=\"Host\"", "attachedToRef=\"Unknown\""),
        text.replace("attachedToRef=\"Host\"", "attachedToRef=\"Start_1\""),
        text.replace("attachedToRef=\"Host\"", "attachedToRef=\"Deadline\""),
        text.replace("cancelActivity=\"false\"", "cancelActivity=\"none\""),
        text.replace("targetRef=\"Host\"", "targetRef=\"Receive\""),
    ] {
        assert_ne!(changed, text);
        assert!(super::inspect(changed.as_bytes()).is_err());
    }
    Ok(())
}

#[test]
fn partner_waits_keep_message_timer_and_receive_task() -> Result<(), Failure> {
    let src = sample_file("fixtures/partner-waits.bpmn")?;
    let task = src
        .replace(
            r#"intermediateCatchEvent id="Receive""#,
            r#"receiveTask id="Receive" messageRef="Answer""#,
        )
        .replace(
            r#"<bpmn:messageEventDefinition id="Reply" messageRef="Answer"/>"#,
            "",
        )
        .replacen("</bpmn:intermediateCatchEvent>", "</bpmn:receiveTask>", 1)
        .replace(
            r#"x="311" y="62" width="36" height="36""#,
            r#"x="260" y="42" width="138" height="76""#,
        )
        .replace(r#"x="329" y="62""#, r#"x="329" y="42""#)
        .replace(r#"x="311" y="80""#, r#"x="260" y="80""#)
        .replace(r#"x="347" y="80""#, r#"x="398" y="80""#);
    check_mixed_partner_waits(&task)?;
    for input in [src, task] {
        let (p, access) = super::inspect(input.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        assert!(p.names_only());
        let q = p
            .renamed(&key("Receive")?, Some("回答を確認"))
            .map_err(Failure::Edit)?;
        let copy = read_bpmn(&write_bpmn(&q)?)?;
        assert_eq!(copy, q);
        assert_eq!(comparison_report(&p, &copy)?.changes().count(), 1);
        let (other, access) = super::inspect(input.replace("P1D", "PT2H").as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        assert_eq!(comparison_report(&p, &other)?.changes().count(), 1);
    }
    Ok(())
}

fn check_mixed_partner_waits(task: &str) -> Result<(), Failure> {
    let (before, timer) = task
        .split_once("<bpmn:timerEventDefinition")
        .ok_or(Failure::InvalidText)?;
    let (_, after) = timer
        .split_once("</bpmn:timerEventDefinition>")
        .ok_or(Failure::InvalidText)?;
    let mixed = alloc::format!(
        r#"{before}<bpmn:messageEventDefinition id="Reply" messageRef="Answer"/>{after}"#
    );
    let (blocked, access) = super::inspect(mixed.as_bytes())?;
    assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
    assert!(write_bpmn(&blocked).is_err());
    Ok(())
}

#[test]
fn partner_waits_protect_invalid_routes_and_references() -> Result<(), Failure> {
    let src = sample_file("fixtures/partner-waits.bpmn")?;
    for bad in [
        src.replace(r#"sourceRef="Partner""#, r#"sourceRef="Office""#),
        src.replace(
            r#"sourceRef="Partner" targetRef="Receive""#,
            r#"sourceRef="Receive" targetRef="Partner""#,
        ),
        src.replace(r#"messageRef="Answer""#, r#"messageRef="Office""#),
        src.replace(r#"gatewayDirection="Diverging""#, r#"instantiate="true""#),
        src.replace(r#"targetRef="End_2""#, r#"targetRef="Receive""#),
        src.replace(r#"targetRef="End_1""#, r#"targetRef="Partner""#),
        src.replace(
            r#"sourceRef="Partner" targetRef="Receive""#,
            r#"sourceRef="Partner" targetRef="Deadline""#,
        ),
    ] {
        if let Ok((p, access)) = super::inspect(bad.as_bytes()) {
            assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
            assert!(write_bpmn(&p).is_err());
        }
    }
    Ok(())
}

#[test]
fn event_gateway_roundtrip_and_edits() -> Result<(), Failure> {
    let text = sample_file("fixtures/event-gateway.bpmn")?;
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p.nodes()[1].kind(), NodeKind::EventBased);
    let gateway = key("Gateway_1")?;
    let receive = key("Receive")?;
    let branch = key("Flow_2")?;
    let start = key("Start_1")?;
    let other = key("End_1")?;
    assert_eq!(
        p.check_flow_condition(&p.flows()[1]),
        Err(DiagramRejection::InvalidCondition)
    );
    assert_eq!(p.removed(&branch), Err(DiagramRejection::InvalidOutgoing));
    assert_eq!(p.removed(&receive), Err(DiagramRejection::InvalidOutgoing));
    assert_eq!(
        p.with_connection(key("Extra")?, &start, &receive),
        Err(DiagramRejection::InvalidTarget)
    );
    assert_eq!(
        p.reconnected(&branch, &gateway, &other),
        Err(DiagramRejection::InvalidTarget)
    );
    assert_eq!(
        p.reconnected(&key("Flow_5")?, &key("Deadline")?, &receive),
        Err(DiagramRejection::InvalidTarget)
    );
    let changed = p
        .renamed(&gateway, Some("返答待ち"))
        .map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&changed)?)?, changed);
    Ok(())
}

#[test]
fn event_gateway_protects_incomplete_or_unsupported_waits() -> Result<(), Failure> {
    let text = sample_file("fixtures/event-gateway.bpmn")?;
    let incomplete = text
        .replace("<bpmn:outgoing>Flow_2</bpmn:outgoing>", "")
        .replace("<bpmn:incoming>Flow_2</bpmn:incoming>", "")
        .replace(
            r#"<bpmn:sequenceFlow id="Flow_2" sourceRef="Gateway_1" targetRef="Receive"/>"#,
            "",
        );
    let mut skip = false;
    let one: alloc::string::String = incomplete
        .lines()
        .filter(|line| {
            skip |= line.contains("FlowDI_E_Flow_2");
            let keep = !skip;
            skip &= !line.contains("</bpmndi:BPMNEdge>");
            keep
        })
        .collect();
    for changed in [
        one,
        text.replace("gatewayDirection=", "instantiate=\"true\" gatewayDirection="),
        text.replace("gatewayDirection=", "eventGatewayType=\"Parallel\" gatewayDirection="),
        text.replace("intermediateCatchEvent", "intermediateThrowEvent"),
        text.replace("targetRef=\"Receive\"/>", "targetRef=\"Receive\"><bpmn:conditionExpression xsi:type=\"bpmn:tFormalExpression\">x</bpmn:conditionExpression></bpmn:sequenceFlow>"),
    ] {
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn link_event_keeps_definition_name_after_display_rename() -> Result<(), Failure> {
    let text = sample_file("fixtures/link-events.bpmn")?;
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p.flows().len(), 4);
    assert_eq!(p.nodes()[3].link_name(), Some("受付 & 続き"));
    assert_eq!(p.nodes()[4].event_id(), Some(&key("To")?));
    let changed = p
        .renamed(&key("Done")?, Some("次のページ"))
        .map_err(Failure::Edit)?;
    let bytes = write_bpmn(&changed)?;
    let saved = core::str::from_utf8(&bytes).map_err(|_| Failure::InvalidText)?;
    assert_eq!(saved.matches(r#"name="受付 &amp; 続き""#).count(), 2);
    assert!(saved.contains("次のページ"));
    assert_eq!(read_bpmn(&bytes)?, changed);
    Ok(())
}

#[test]
fn link_event_protects_orphans_and_direction() -> Result<(), Failure> {
    let text = sample_file("fixtures/link-events.bpmn")?;
    let (p, _access) = super::inspect(text.as_bytes())?;
    for id in ["Send", "Done", "F3", "F5", "Task_3", "End_1"] {
        assert!(p.removed(&key(id)?).is_err());
    }
    let from = key("Send")?;
    let to = key("Done")?;
    let end = key("End_1")?;
    let task = key("Task_3")?;
    assert!(p.connection_layout(&from, &end).is_err());
    assert!(p.connection_layout(&task, &to).is_err());
    assert!(p.connection_layout(&to, &task).is_err());
    assert!(p.reconnected(&key("F3")?, &task, &end).is_err());
    assert!(p.reconnected(&key("F5")?, &task, &end).is_err());
    Ok(())
}

#[test]
fn link_event_protects_missing_name_and_unhandled_children() -> Result<(), Failure> {
    let text = sample_file("fixtures/link-events.bpmn")?;
    for changed in [
        text.replacen(r#" name="受付 &amp; 続き""#, "", 1),
        text.replacen("受付 &amp; 続き", " ", 1),
        text.replacen("受付 &amp; 続き", "別のリンク", 1),
        text.replacen(
            r#"name="受付 &amp; 続き"/>"#,
            r#"name="受付 &amp; 続き"><bpmn:target>To</bpmn:target></bpmn:linkEventDefinition>"#,
            1,
        ),
    ] {
        assert_ne!(text, changed);
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn conditional_event_read_and_rename() -> Result<(), Failure> {
    use flow_domain::{BoundaryEvent as B, EventExpressionKind as K, IntermediateEvent as E};
    let text = sample_file("fixtures/conditional-events.bpmn")?;
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p.nodes()[0].kind(), NodeKind::ConditionalStart);
    assert_eq!(
        p.nodes()[1].kind(),
        NodeKind::Intermediate(E::ConditionalCatch)
    );
    assert_eq!(p.nodes()[6].kind(), NodeKind::Boundary(B::Conditional));
    assert!(p.nodes()[6].non_interrupting());
    let start = p.nodes()[0]
        .event_expression()
        .ok_or(Failure::InvalidText)?;
    assert_eq!(
        (start.kind, start.text.as_str(), start.formal),
        (K::Condition, "", false)
    );
    let changed = p
        .renamed(&key("Receive")?, Some("数量チェック"))
        .map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&changed)?)?, changed);
    Ok(())
}

#[test]
fn conditional_event_preserves_formal_expression_and_id() -> Result<(), Failure> {
    let text = sample_file("fixtures/conditional-events.bpmn")?;
    let (p, _access) = super::inspect(text.as_bytes())?;
    let n = &p.nodes()[1];
    let expr = n.event_expression().ok_or(Failure::InvalidText)?;
    assert_eq!(expr.id, Some(key("Task_1")?));
    assert_eq!(expr.language.as_deref(), Some("urn:example:expr"));
    assert!(expr.formal);
    assert_eq!(expr.text, "数 > 0 && 数 < 10");
    assert!(!n.kind().message_to(NodeKind::Pool));
    assert!(super::inspect(text.replace("Task_1", "Task_3").as_bytes()).is_err());
    Ok(())
}

#[test]
fn conditional_event_protects_invalid_expression_and_owner() -> Result<(), Failure> {
    let text = sample_file("fixtures/conditional-events.bpmn")?;
    for changed in [
        text.replace("<bpmn:condition/>",""),
        text.replace("<bpmn:condition/>","<bpmn:condition/><bpmn:condition/>"),
        text.replace("<bpmn:condition/>","<bpmn:timeDate/>"),
        text.replace("<bpmn:condition/>",r#"<bpmn:condition language="x"/>"#),
        text.replace("<bpmn:definitions ",r#"<bpmn:definitions xmlns:m="urn:example:shipping" "#).replace("中止</bpmn:condition>","m:stopped</bpmn:condition>"),
        text.replace("bpmn:tFormalExpression","dc:tFormalExpression"),
        text.replace("bpmn:tFormalExpression","bpmn:tOther"),
        text.replace("中止</bpmn:condition>","<bpmn:extensionElements/></bpmn:condition>"),
        text.replace("</bpmn:intermediateThrowEvent>","<bpmn:conditionalEventDefinition><bpmn:condition/></bpmn:conditionalEventDefinition></bpmn:intermediateThrowEvent>"),
        sample_file("fixtures/timers.bpmn")?.replace("timeCycle","condition"),
    ]{
        assert_ne!(changed,text);
        let(p,access)=super::inspect(changed.as_bytes())?;
        assert!(matches!(access,crate::DocumentAccess::ReadOnly(_)),"{changed}");
        assert_eq!(write_bpmn(&p),Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn conditional_event_can_wait_beside_timer() -> Result<(), Failure> {
    let text = sample_file("fixtures/event-gateway.bpmn")?.replace(
        r#"<bpmn:messageEventDefinition id="Reply"/>"#,
        "<bpmn:conditionalEventDefinition><bpmn:condition/></bpmn:conditionalEventDefinition>",
    );
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert!(p.nodes()[2].kind().is_conditional_event());
    assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    Ok(())
}

#[test]
fn timer_event_duration_cycle_and_edit() -> Result<(), Failure> {
    use flow_domain::EventExpressionKind;
    let text = sample_file("fixtures/timers.bpmn")?;
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let start = &p.nodes()[0];
    assert_eq!(start.kind(), NodeKind::TimerStart);
    assert!(!start.kind().can_end_flow());
    assert_eq!(
        start.event_expression().map(|v| v.kind),
        Some(EventExpressionKind::Cycle)
    );
    let catch = &p.nodes()[1];
    let expr = catch.event_expression().ok_or(Failure::InvalidText)?;
    assert_eq!(expr.kind, EventExpressionKind::Duration);
    assert_eq!(expr.text, "PT30M");
    assert!(p.document_ids().any(|key| key.as_str() == "Task_1"));
    let changed = p.renamed(catch.id(), Some("待機")).map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&changed)?)?, changed);
    Ok(())
}

#[test]
fn timer_event_date_expression_type_and_language() -> Result<(), Failure> {
    let text = sample_file("fixtures/timers.bpmn")?
        .replace("timeDuration", "timeDate")
        .replace("PT30M", "2027-01-02T<![CDATA[09:00:00]]>Z")
        .replace("id=\"Task_1\"", "id=\"Task_1\" language=\"urn:calendar\"");
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let expr = p.nodes()[1]
        .event_expression()
        .ok_or(Failure::InvalidText)?;
    assert_eq!(expr.kind, flow_domain::EventExpressionKind::Date);
    assert_eq!(expr.language.as_deref(), Some("urn:calendar"));
    assert!(expr.formal);
    assert_eq!(expr.text, "2027-01-02T09:00:00Z");
    assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    Ok(())
}

#[test]
fn timer_event_empty_and_plain_are_distinct() -> Result<(), Failure> {
    let text = sample_file("fixtures/intermediate.bpmn")?;
    let d = "<bpmn:messageEventDefinition id=\"Task_1\"/>";
    for (definition, value) in [
        ("<bpmn:timerEventDefinition/>", None),
        (
            "<bpmn:timerEventDefinition><bpmn:timeDuration>P1D</bpmn:timeDuration></bpmn:timerEventDefinition>",
            Some("P1D"),
        ),
        (
            "<bpmn:timerEventDefinition><bpmn:timeDuration/></bpmn:timerEventDefinition>",
            Some(""),
        ),
    ] {
        let (p, access) = super::inspect(text.replace(d, definition).as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        let n = &p.nodes()[1];
        assert!(n.kind().is_timer());
        assert_eq!(n.event_expression().map(|v| v.text.as_str()), value);
        assert!(!n.event_expression().is_some_and(|v| v.formal));
        assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    }
    Ok(())
}

#[test]
fn timer_event_protects_conflicts_types_and_other_owners() -> Result<(), Failure> {
    let text = sample_file("fixtures/timers.bpmn")?;
    for changed in [
        text.replace("</bpmn:timeCycle>", "</bpmn:timeCycle><bpmn:timeDate/>"),
        text.replace("</bpmn:timeCycle>", "</bpmn:timeCycle><bpmn:timeCycle/>"),
        text.replace("bpmn:tFormalExpression", "dc:tFormalExpression"),
        text.replace("bpmn:tFormalExpression", "bpmn:tOther"),
        text.replace("PT30M", "<bpmn:extensionElements/>"),
        text.replace(
            "<bpmn:messageEventDefinition/>",
            "<bpmn:timerEventDefinition/>",
        ),
        text.replace("<bpmn:timeDuration ", r#"<bpmn:timeDuration custom="x" "#),
        text.replace(
            "<bpmn:definitions ",
            r#"<bpmn:definitions xmlns:lost="urn:example:shipping" "#,
        )
        .replace("PT30M", "lost:delay"),
    ] {
        assert_ne!(changed, text);
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn terminate_end_with_and_without_definition_id() -> Result<(), Failure> {
    let text = sample_file("fixtures/terminate.bpmn")?;
    for xml in [text.clone(), text.replace(r#" id="Stop_1""#, "")] {
        let (p, access) = super::inspect(xml.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        assert_eq!(p.nodes()[4].kind(), NodeKind::End);
        let n = &p.nodes()[5];
        assert_eq!(n.kind(), NodeKind::TerminateEnd);
        assert_eq!(n.event_id().is_some(), xml.contains("Stop_1"));
        assert!(!n.kind().can_start_connection());
        assert!(n.kind().can_end_flow());
        assert!(!NodeKind::Pool.message_to(n.kind()));
        let renamed = p.renamed(n.id(), Some("中止")).map_err(Failure::Edit)?;
        assert_eq!(read_bpmn(&write_bpmn(&renamed)?)?, renamed);
    }
    Ok(())
}

#[test]
fn terminate_end_rejects_unsupported_definitions_and_invalid_connections() -> Result<(), Failure> {
    let text = sample_file("fixtures/terminate.bpmn")?;
    let d = r#"<bpmn:terminateEventDefinition id="Stop_1"/>"#;
    for changed in [
        text.replace(
            d,
            "<bpmn:terminateEventDefinition/><bpmn:terminateEventDefinition/>",
        ),
        text.replace(
            d,
            "<bpmn:messageEventDefinition/><bpmn:terminateEventDefinition/>",
        ),
        text.replace(d, r#"<bpmn:terminateEventDefinition name="extra"/>"#),
        text.replace(
            r#"id="Start_1"/>"#,
            r#"id="Start_1"><bpmn:terminateEventDefinition/></bpmn:startEvent>"#,
        ),
    ] {
        assert_ne!(text, changed);
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    for changed in [
        text.replace("Stop_1", "Task_1"),
        text.replace(r#"sourceRef="Task_2""#, r#"sourceRef="End_2""#),
    ] {
        assert!(super::inspect(changed.as_bytes()).is_err());
    }
    Ok(())
}

#[test]
fn message_catch_preserves_definition_and_communication_when_unassigned() -> Result<(), Failure> {
    let xml = sample_file("fixtures/message-events.bpmn")?
        .replace("startEvent", "intermediateCatchEvent")
        .replace(
            r#"sourceRef="Pool_1""#,
            r#"sourceRef="Pool_1" messageRef="Order""#,
        );
    let (p, access) = super::inspect(xml.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let changed = p
        .assigned_message(None, &key("Start_1")?, None)
        .map_err(Failure::Edit)?;
    assert_eq!(changed.nodes()[0].event_id(), Some(&key("OrderEvent")?));
    assert_eq!(changed.flows(), p.flows());
    assert!(changed.removed_message(&key("Order")?).is_err());
    assert_eq!(read_bpmn(&write_bpmn(&changed)?)?, changed);
    let wrong = xml.replace(r#"sourceRef="Pool_1""#, r#"sourceRef="Task_2""#);
    let result = super::inspect(wrong.as_bytes());
    if let Ok((p, access)) = result {
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert!(write_bpmn(&p).is_err());
    }
    Ok(())
}

#[test]
fn message_catch_in_called_process_shares_the_declaration() -> Result<(), Failure> {
    let sample=sample_file("fixtures/process-pages.bpmn")?
        .replace(r#"<bpmn:callActivity id="Check" calledElement="Inspect" name="機材を点検"/>"#,r#"<bpmn:intermediateCatchEvent id="Check" name="連絡を待つ"><bpmn:messageEventDefinition messageRef="Notice"/></bpmn:intermediateCatchEvent>"#)
        .replace("<bpmn:globalTask ",r#"<bpmn:message id="Notice" name="連絡"/><bpmn:globalTask "#);
    let (p, access) = super::inspect(sample.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p.message_usage().get(&key("Notice")?), Some(&1));
    assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    Ok(())
}

#[test]
fn boundary_message_keeps_default_and_compares_interrupt_change() -> Result<(), Failure> {
    let event = key("Edge")?;
    let p = sample_file("fixtures/message-events.bpmn")?;
    let (source, _) = super::inspect(p.as_bytes())?;
    let order = key("Order")?;
    let new = source
        .attached_message(&key("Task_1")?, event.clone(), true)
        .and_then(|p| p.assigned_message(None, &event, Some(&order)))
        .map_err(Failure::Edit)?;
    let text = xml(&new)?;
    assert!(text.contains("cancelActivity=\"true\""));
    assert_eq!(read_bpmn(text.as_bytes())?, new);
    let omitted = read_bpmn(text.replace(" cancelActivity=\"true\"", "").as_bytes())?;
    assert_eq!(
        omitted
            .changed_interrupt(&event, true)
            .map_err(Failure::Edit)?,
        omitted
    );
    assert_eq!(comparison_report(&new, &omitted)?.changes().count(), 0);
    let changed = omitted
        .changed_interrupt(&event, false)
        .map_err(Failure::Edit)?;
    assert_eq!(comparison_report(&new, &changed)?.changes().count(), 1);
    let text = xml(&changed)?;
    assert!(text.contains("cancelActivity=\"false\""));
    assert_eq!(read_bpmn(text.as_bytes())?, changed);
    Ok(())
}

#[test]
fn message_event_endpoints_match_editing_rules() -> Result<(), Failure> {
    let text = sample_file("fixtures/message-events.bpmn")?;
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p.nodes()[0].kind(), NodeKind::MessageStart);
    assert_eq!(p.nodes()[3].kind(), NodeKind::MessageEnd);
    assert_eq!(p.nodes()[0].message_ref(), Some(&key("Order")?));
    assert_eq!(p.nodes()[3].message_ref(), Some(&key("Pickup")?));
    for (a, b, ok) in [
        ("Start_1", "Pool_1", false),
        ("Pool_1", "End_1", false),
        ("End_1", "Task_1", false),
        ("Task_2", "Start_1", false),
        ("Pool_1", "Start_1", true),
        ("End_1", "Pool_2", true),
    ] {
        assert_eq!(p.connection_layout(&key(a)?, &key(b)?).is_ok(), ok);
    }
    assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    Ok(())
}

#[test]
fn message_event_import_rejects_reversed_connections() -> Result<(), Failure> {
    let text = sample_file("fixtures/message-events.bpmn")?;
    for (a, b) in [
        (r#"targetRef="Start_1""#, r#"targetRef="End_1""#),
        (r#"sourceRef="End_1""#, r#"sourceRef="Start_1""#),
        (r#"sourceRef="Start_1""#, r#"sourceRef="End_1""#),
        (r#"targetRef="End_1""#, r#"targetRef="Start_1""#),
        (
            r#"<bpmn:messageEventDefinition id="OrderEvent" messageRef="Order"/>"#,
            "",
        ),
    ] {
        let changed = text.replacen(a, b, 1);
        assert_ne!(changed, text);
        assert!(super::inspect(changed.as_bytes()).is_err(), "{a}");
    }
    Ok(())
}

#[test]
fn message_event_intermediate_pool_direction_and_reconnect() -> Result<(), Failure> {
    let text = sample_file("fixtures/message-events.bpmn")?
        .replace("startEvent", "intermediateCatchEvent")
        .replace("endEvent", "intermediateThrowEvent");
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let flow = key("Flow_4")?;
    let pool = key("Pool_2")?;
    let start = key("Start_1")?;
    let end = key("End_1")?;
    assert!(p.reconnected(&flow, &start, &pool).is_err());
    assert!(p.reconnected(&flow, &pool, &end).is_err());
    let edit = p.reconnected(&flow, &pool, &start).map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&edit)?)?, edit);
    Ok(())
}

#[test]
fn message_round_trip_and_external_protection() -> Result<(), Failure> {
    let sample = sample_file("fixtures/messages.bpmn")?;
    let p = read_bpmn(sample.as_bytes())?;
    assert_eq!(p.pools().count(), 2);
    assert_eq!(p.flows().iter().filter(|f| f.is_message()).count(), 2);
    assert_eq!(xml(&p)?, sample.replace("\r\n", "\n"));
    for (a, b) in [
        ("processRef=\"Process_1\"", "processRef=\"other\""),
        ("sourceRef=\"Pool_1\"", "sourceRef=\"Task_2\""),
        ("targetRef=\"Task_2\"", "targetRef=\"Pool_2\""),
        ("x=\"14\"", "x=\"99\""),
        (
            "<bpmn:messageFlow ",
            "<bpmn:messageFlow messageRef=\"vendor\" ",
        ),
    ] {
        let changed = sample.replacen(a, b, 1);
        assert_ne!(changed, sample);
        if let Ok((doc, _access)) = super::inspect(changed.as_bytes()) {
            assert_eq!(write_bpmn(&doc), Err(Failure::ReviewOnly), "{a}");
        }
    }
    Ok(())
}

#[test]
fn subplane_preserves_separate_coordinates_and_main_insertions() -> Result<(), Failure> {
    let input = sample_file("fixtures/subplane.bpmn")?;
    let (p, access) = super::inspect(input.as_bytes())?;
    let sub = key("SubProcess_1")?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p.subplane(), Some(&sub));
    assert_eq!(
        (p.visible_nodes().count(), p.visible_flows().count()),
        (3, 2)
    );
    let task = FlowNode::placed(
        key("Added")?,
        NodeKind::Task,
        Some("追加"),
        Bounds::new(950., 10., 130., 70.)
            .map_err(DiagramRejection::from)
            .map_err(Failure::Edit)?,
    )
    .map_err(Failure::Edit)?;
    let moved = p.moved(&sub, 121., 100.).map_err(Failure::Edit)?;
    let edited = moved
        .with_added_node(task)
        .map_err(|_| Failure::InvalidId)?;
    let saved = xml(&edited)?;
    let (main, detail) = saved
        .split_once("FlowDI_SubDiagram")
        .ok_or(Failure::InvalidText)?;
    assert!(main.contains(r#"bpmnElement="Added""#));
    let before = xml(&p)?;
    assert_eq!(
        before
            .split_once("FlowDI_SubDiagram")
            .map(|(_, child)| child),
        Some(detail)
    );
    assert_eq!(read_bpmn(saved.as_bytes())?, edited);
    let removed = edited.removed(&sub).map_err(Failure::Edit)?;
    assert_eq!(xml(&removed)?.matches("<bpmndi:BPMNDiagram ").count(), 1);
    Ok(())
}

#[test]
fn subplane_rejects_foreign_owner_cross_plane_placement_and_extensions() -> Result<(), Failure> {
    let input = sample_file("fixtures/subplane.bpmn")?;
    let marker = r#"id="DetailPlane" bpmnElement="SubProcess_1""#;
    for (old, new) in [
        (marker, r#"id="DetailPlane" bpmnElement="Process_1""#),
        (marker, r#"id="DetailPlane" bpmnElement="Start_2""#),
        (marker, r#"id="DetailPlane" bpmnElement="missing""#),
        (r#"isExpanded="false""#, r#"isExpanded="true""#),
        (
            r#"id="Detail""#,
            r#"id="Detail" documentation="内訳の情報""#,
        ),
    ] {
        let modified = input.replace(old, new);
        assert_ne!(modified, input);
        assert_review_subplane(&modified)?;
    }
    let start = input
        .find(r#" <bpmndi:BPMNEdge id="FlowDI_E_Flow_2""#)
        .ok_or(Failure::InvalidText)?;
    let end = start
        + input[start..]
            .find("</bpmndi:BPMNEdge>")
            .ok_or(Failure::InvalidText)?
        + "</bpmndi:BPMNEdge>".len();
    let edge = &input[start..end];
    assert_review_subplane(&input.replace(edge, "").replacen(
        "</bpmndi:BPMNPlane>",
        &alloc::format!("{edge}</bpmndi:BPMNPlane>"),
        1,
    ))
}

fn assert_review_subplane(xml: &str) -> Result<(), Failure> {
    let (p, access) = super::inspect(xml.as_bytes())?;
    assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
    assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    Ok(())
}

#[test]
fn subprocess_nested_links_round_trip() -> Result<(), Failure> {
    let text = sample_file("fixtures/subprocess.bpmn")?.replace("\r\n", "\n");
    let p = read_bpmn(text.as_bytes())?;
    let id = key("SubProcess_1")?;
    let collapsed = p.toggled(&id).map_err(Failure::Edit)?;
    assert_eq!(
        xml(&collapsed)?,
        text.replace("isExpanded=\"true\"", "isExpanded=\"false\"")
    );
    assert_eq!(
        read_bpmn(xml(&collapsed)?.as_bytes())?
            .toggled(&id)
            .map_err(Failure::Edit)?,
        p
    );
    let ext = text
        .replace(
            "name=\"出荷準備\">",
            "name=\"出荷準備\"><bpmn:incoming>Flow_1</bpmn:incoming>",
        )
        .replace(
            "id=\"Start_2\"/>",
            "id=\"Start_2\"><bpmn:outgoing>Flow_2</bpmn:outgoing></bpmn:startEvent>",
        );
    let (doc, access) = super::inspect(ext.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(doc.incoming_refs(&id), &[key("Flow_1")?]);
    assert_eq!(read_bpmn(&write_bpmn(&doc)?)?, doc);
    Ok(())
}

#[test]
fn subprocess_activity_defaults_preserve_omissions() -> Result<(), Failure> {
    let text = sample_file("fixtures/subprocess.bpmn")?;
    for attrs in [
        r#"triggeredByEvent="0" startQuantity="1" completionQuantity="1" isForCompensation="0""#,
        r#"triggeredByEvent="false""#,
        r#"completionQuantity="1""#,
    ] {
        let input = text.replace(
            "<bpmn:subProcess ",
            &alloc::format!("<bpmn:subProcess {attrs} "),
        );
        let (doc, access) = super::inspect(input.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        let changed = doc.toggled(&key("SubProcess_1")?).map_err(Failure::Edit)?;
        let saved = xml(&changed)?;
        assert!(saved.contains(&attrs.replace("\"0\"", "\"false\"")));
        assert_eq!(
            saved.matches("triggeredByEvent=").count(),
            usize::from(attrs.contains("triggeredByEvent"))
        );
        assert_eq!(
            saved.matches("startQuantity=").count(),
            usize::from(attrs.contains("startQuantity"))
        );
        assert_eq!(read_bpmn(saved.as_bytes())?, changed);
    }
    Ok(())
}

fn triggered_copy(
    xml: &str,
    value: &str,
) -> Result<(flow_domain::Process, crate::DocumentAccess), Failure> {
    let start = alloc::format!(r#"<bpmn:subProcess triggeredByEvent="{value}" "#);
    super::inspect(xml.replacen("<bpmn:subProcess ", &start, 1).as_bytes())
}

#[test]
fn subprocess_trigger_review_matches_boolean_spellings() -> Result<(), Failure> {
    let xml = sample_file("fixtures/subprocess.bpmn")?;
    let (old, _) = super::inspect(xml.as_bytes())?;
    for v in ["false", "0"] {
        let (p, _) = triggered_copy(&xml, v)?;
        assert_eq!(comparison_report(&old, &p)?.changes().count(), 0);
    }
    let (event, access) = triggered_copy(&xml, "true")?;
    assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
    assert_eq!(write_bpmn(&event), Err(Failure::ReviewOnly));
    let (same, _) = triggered_copy(&xml, "1")?;
    assert_eq!(comparison_report(&event, &same)?.changes().count(), 0);
    Ok(())
}

#[test]
fn subprocess_trigger_review_keeps_event_inputs_protected() -> Result<(), Failure> {
    let xml = sample_file("fixtures/subprocess.bpmn")?;
    let (old, _) = super::inspect(xml.as_bytes())?;
    for (v, meaning) in [
        ("1", "イベント起動"),
        ("unknown", "起動指定を解釈できません"),
    ] {
        let (p, _) = triggered_copy(&xml, v)?;
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
        let report = comparison_report(&old, &p)?;
        assert_eq!(report.changes().count(), 1);
        assert_eq!(report.count(flow_review::ChangeKind::Pending), 1);
        let text = alloc::format!("{}", report.without_layout());
        for expected in [
            "SubProcess_1",
            "起動指定が変わりました",
            "通常起動",
            meaning,
        ] {
            assert!(text.contains(expected), "{text}");
        }
    }
    Ok(())
}

#[test]
fn event_subprocess_import_edits_and_folds() -> Result<(), Failure> {
    let source = sample_file("fixtures/event-subprocess.bpmn")?;
    for flag in ["true", "1"] {
        let input = source.replace(
            r#"triggeredByEvent="true""#,
            &alloc::format!(r#"triggeredByEvent="{flag}""#),
        );
        let (p, access) = super::inspect(input.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        let owner = p.nodes()[1].id();
        let changed = p
            .renamed(owner, Some("通知を受信"))
            .and_then(|q| q.toggled(owner))
            .map_err(Failure::Edit)?;
        let saved = xml(&changed)?;
        assert!(saved.contains(r#"triggeredByEvent="true""#));
        assert!(saved.contains(r#"messageEventDefinition id="Entry""#));
        assert_eq!(read_bpmn(saved.as_bytes())?, changed);
        assert_eq!(
            changed
                .toggled(owner)
                .map_err(Failure::Edit)?
                .visible_nodes()
                .count(),
            p.nodes().len()
        );
    }
    Ok(())
}

#[test]
fn message_start_in_an_ordinary_subprocess_is_protected() -> Result<(), Failure> {
    let source = sample_file("fixtures/event-subprocess.bpmn")?;
    for flag in [r#"triggeredByEvent="false""#, ""] {
        let xml = source.replace(r#"triggeredByEvent="true""#, flag);
        assert_ne!(xml, source);
        let (p, access) = super::inspect(xml.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert!(write_bpmn(&p).is_err());
    }
    Ok(())
}

#[test]
fn event_subprocess_rejects_edits_that_break_the_trigger() -> Result<(), Failure> {
    let input = sample_file("fixtures/event-subprocess.bpmn")?;
    let (p, _) = super::inspect(input.as_bytes())?;
    let id = |i: usize| p.nodes()[i].id();
    assert!(p.removed(id(2)).is_err());
    let extra = ElementId::parse("Extra").map_err(|_| Failure::InvalidId)?;
    let start = FlowNode::placed(
        extra.clone(),
        NodeKind::Start,
        None,
        NodeKind::Start
            .initial_bounds(200., 80.)
            .map_err(|_| Failure::MissingDiagram)?,
    )
    .map_err(Failure::Edit)?;
    assert!(p.scoped_node(start).is_err());
    for (from, to) in [(0, 1), (1, 6), (3, 2)] {
        assert!(p.connection_layout(id(from), id(to)).is_err());
        assert!(p.with_connection(extra.clone(), id(from), id(to)).is_err());
    }
    assert!(p.reconnected(p.flows()[3].id(), id(0), id(1)).is_err());
    assert!(write_bpmn(&p.removed(id(1)).map_err(Failure::Edit)?).is_ok());
    Ok(())
}

#[test]
fn event_subprocess_interrupting_defaults_and_numeric_forms() -> Result<(), Failure> {
    let xml_text = sample_file("fixtures/event-subprocess.bpmn")?;
    let (old, _) = super::inspect(xml_text.as_bytes())?;
    for (raw, value) in [("0", false), ("false", false), ("true", true), ("1", true)] {
        let text = xml_text.replace(
            r#"id="Start_2""#,
            &alloc::format!(r#"id="Start_2" isInterrupting="{raw}""#),
        );
        let (p, access) = super::inspect(text.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        assert_eq!(p.nodes()[2].start_interrupting(), Some(value));
        assert_eq!(p.nodes()[2].non_interrupting(), !value);
        let saved = xml(&p)?;
        assert!(saved.contains(&alloc::format!(r#"isInterrupting="{value}""#)));
        assert_eq!(read_bpmn(saved.as_bytes())?, p);
        let report = comparison_report(&old, &p)?;
        assert_eq!(report.changes().count(), usize::from(!value));
        let reason = alloc::format!("{}", report.without_layout());
        assert_eq!(reason.contains("開始イベントの割込指定"), !value);
        assert_eq!(reason.contains("false（非割込）"), !value);
    }
    Ok(())
}

#[test]
fn event_subprocess_preserves_timer_condition_and_signal() -> Result<(), Failure> {
    let base = sample_file("fixtures/event-subprocess.bpmn")?
        .replace(r#"id="Start_2""#, r#"id="Start_2" isInterrupting="false""#);
    for (kind, def) in [
        (
            NodeKind::TimerStart,
            r#"<bpmn:timerEventDefinition id="Entry"><bpmn:timeDuration>PT5M</bpmn:timeDuration></bpmn:timerEventDefinition>"#,
        ),
        (
            NodeKind::ConditionalStart,
            r#"<bpmn:conditionalEventDefinition id="Entry"><bpmn:condition id="Rule" xsi:type="bpmn:tFormalExpression" language="urn:rule">a &lt; 3</bpmn:condition></bpmn:conditionalEventDefinition>"#,
        ),
        (
            NodeKind::SignalStart,
            r#"<bpmn:signalEventDefinition id="Entry"/>"#,
        ),
    ] {
        let text = base.replace(r#"<bpmn:messageEventDefinition id="Entry"/>"#, def);
        let (p, access) = super::inspect(text.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        let start = &p.nodes()[2];
        assert_eq!(start.kind(), kind);
        assert!(start.non_interrupting());
        let q = p.toggled(p.nodes()[1].id()).map_err(Failure::Edit)?;
        let bytes = write_bpmn(&q)?;
        let reopened = read_bpmn(&bytes)?;
        assert_eq!(q, reopened);
        assert_eq!(comparison_report(&q, &reopened)?.changes().count(), 0);
    }
    Ok(())
}

#[test]
fn event_subprocess_protects_incomplete_or_unhandled_input() -> Result<(), Failure> {
    let input = sample_file("fixtures/event-subprocess.bpmn")?;
    let start = r#"<bpmn:startEvent id="Start_2">"#;
    let def = r#"<bpmn:messageEventDefinition id="Entry"/>"#;
    for (from, to) in [
        (
            start,
            r#"<bpmn:startEvent id="Start_2" isInterrupting="maybe">"#,
        ),
        (
            r#"<bpmn:startEvent id="Start_1"/>"#,
            r#"<bpmn:startEvent id="Start_1" isInterrupting="false"/>"#,
        ),
        (
            r#"<bpmn:startEvent id="Start_2"><bpmn:messageEventDefinition id="Entry"/></bpmn:startEvent>"#,
            r#"<bpmn:task id="Start_2"/>"#,
        ),
        (def, ""),
        (
            def,
            r#"<bpmn:signalEventDefinition id="Entry" signalRef="Missing"/>"#,
        ),
        (def, r#"<bpmn:conditionalEventDefinition id="Entry"/>"#),
        (
            def,
            r#"<bpmn:timerEventDefinition id="Entry"><bpmn:timeDate/><bpmn:timeCycle/></bpmn:timerEventDefinition>"#,
        ),
        (
            def,
            r#"<bpmn:timerEventDefinition/><bpmn:signalEventDefinition/>"#,
        ),
        ("bpmn:userTask", "bpmn:startEvent"),
        (r#"targetRef="End_1""#, r#"targetRef="SubProcess_1""#),
        (r#"sourceRef="Start_1""#, r#"sourceRef="SubProcess_1""#),
        (r#"targetRef="Task_2""#, r#"targetRef="Start_2""#),
    ] {
        let changed = input.replacen(from, to, 1);
        assert_ne!(changed, input);
        if let Ok((p, access)) = super::inspect(changed.as_bytes()) {
            assert!(
                matches!(access, crate::DocumentAccess::ReadOnly(_)),
                "{from}"
            );
            assert!(write_bpmn(&p).is_err());
        }
    }
    Ok(())
}

#[test]
fn nested_empty_subprocess_retains_its_scope() -> Result<(), Failure> {
    let src = sample_file("fixtures/subprocess.bpmn")?.replacen(
        "<bpmn:serviceTask ",
        "<bpmn:subProcess ",
        1,
    );
    let (p, access) = super::inspect(src.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert!(p.names_only());
    let saved = read_bpmn(&write_bpmn(&p)?)?;
    assert_eq!(saved, p);
    assert_eq!(saved.nodes()[4].parent(), Some(&key("SubProcess_1")?));
    assert_eq!(saved.nodes()[4].kind(), NodeKind::SubProcess);
    Ok(())
}

#[test]
fn subprocess_protects_other_scopes_and_event_types() -> Result<(), Failure> {
    let text = sample_file("fixtures/subprocess.bpmn")?;
    for (from, to) in [
        ("sourceRef=\"Start_2\"", "sourceRef=\"Start_1\""),
        ("targetRef=\"End_1\"", "targetRef=\"End_2\""),
        (
            "<bpmn:subProcess ",
            "<bpmn:subProcess triggeredByEvent=\"true\" ",
        ),
        (
            "<bpmn:subProcess ",
            "<bpmn:subProcess triggeredByEvent=\"1\" ",
        ),
        (
            "<bpmn:subProcess ",
            "<bpmn:subProcess isForCompensation=\"true\" ",
        ),
        ("<bpmn:subProcess ", "<bpmn:subProcess startQuantity=\"2\" "),
        (
            "<bpmn:serviceTask ",
            "<bpmn:serviceTask triggeredByEvent=\"false\" ",
        ),
        (
            "<bpmn:serviceTask ",
            r#"<bpmn:subProcess triggeredByEvent="true" "#,
        ),
    ] {
        let changed = text.replacen(from, to, 1);
        assert_ne!(changed, text);
        if let Ok((p, _access)) = super::inspect(changed.as_bytes()) {
            assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly), "{from}");
        }
    }
    Ok(())
}

fn sample_file(path: &str) -> Result<String, Failure> {
    let mut text = String::new();
    File::open(path)
        .and_then(|mut file| file.read_to_string(&mut text))
        .map_err(|_| Failure::InvalidText)?;
    Ok(text)
}

#[test]
fn boolean_attributes_match_supported_spellings_only() -> Result<(), Failure> {
    for path in [
        "fixtures/styled-labels.bpmn",
        "fixtures/office.bpmn",
        "fixtures/directed-shipping.bpmn",
        "fixtures/mixed-model.bpmn",
    ] {
        let sample = sample_file(path)?;
        let numeric = sample
            .replace("=\"true\"", "=\"1\"")
            .replace("=\"false\"", "=\"0\"");
        assert_ne!(sample, numeric);
        let (p, access) = super::inspect(numeric.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        assert_eq!(p, super::inspect(sample.as_bytes())?.0);
        assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    }
    Ok(())
}

#[test]
fn boolean_attributes_leave_numbers_and_strings_untouched() -> Result<(), Failure> {
    let sample = sample_file("fixtures/manual-shipping.bpmn")?
        .replace("isExecutable=\"false\"", "isExecutable=\"&#9;0 \"")
        .replace(
            "name=\"箱に詰める\"",
            "name=\"1\" startQuantity=\"1\" isForCompensation=\"0\"",
        );
    let (p, access) = super::inspect(sample.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let text = xml(&p)?;
    assert!(text.contains("name=\"1\" startQuantity=\"1\" isForCompensation=\"false\""));
    assert!(text.contains("isExecutable=\"false\""));
    Ok(())
}

#[test]
fn boolean_attributes_never_enable_unsupported_semantics() -> Result<(), Failure> {
    let sample = sample_file("fixtures/office.bpmn")?;
    for (from, to) in [
        ("isExecutable=\"false\"", "isExecutable=\"1\""),
        ("isExecutable=\"false\"", "isExecutable=\"00\""),
        ("isExecutable=\"false\"", "isExecutable=\"False\""),
        ("isExecutable=\"false\"", "isExecutable=\"&#160;0\""),
        ("isClosed=\"false\"", "isClosed=\"1\""),
        ("isHorizontal=\"true\"", "isHorizontal=\"0\""),
        ("isHorizontal=\"true\"", "dc:isHorizontal=\"1\""),
        ("<task ", "<task isForCompensation=\"1\" "),
    ] {
        let input = sample.replacen(from, to, 1);
        assert_ne!(input, sample);
        let (p, access) = super::inspect(input.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn diagram_attributes_survive_edit_and_distinguish_omission() -> Result<(), Failure> {
    let sample = sample_file("fixtures/manual-shipping.bpmn")?;
    let (bare, _) = super::inspect(sample.as_bytes())?;
    assert!(bare.diagram_info().is_none());
    let input=sample.replace("<bpmndi:BPMNDiagram ", "<bpmndi:BPMNDiagram name=\"A &amp; B\" documentation=\"引継&#10;第二版\" resolution=\"9.6000E1\" ");
    let (p, access) = super::inspect(input.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let info = p.diagram_info().ok_or(Failure::InvalidText)?;
    assert_eq!(info.name(), Some("A & B"));
    assert_eq!(info.documentation(), Some("引継\n第二版"));
    assert_eq!(info.resolution(), Some("9.6000E1"));
    assert_eq!(p.name(), bare.name());
    let edited = p
        .renamed(&key("Task_3")?, Some("梱包"))
        .map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&edited)?)?, edited);
    Ok(())
}

#[test]
fn diagram_attributes_keep_empty_strings_and_decimal() -> Result<(), Failure> {
    let sample = sample_file("fixtures/manual-shipping.bpmn")?.replace(
        "<bpmndi:BPMNDiagram ",
        "<bpmndi:BPMNDiagram name=\"\" documentation=\"\" resolution=\"96.00000267028808\" ",
    );
    let (p, access) = super::inspect(sample.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let info = p.diagram_info().ok_or(Failure::InvalidText)?;
    assert_eq!((info.name(), info.documentation()), (Some(""), Some("")));
    assert_eq!(info.resolution(), Some("96.00000267028808"));
    assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    Ok(())
}

#[test]
fn diagram_attributes_protect_invalid_values_and_multiple_diagrams() -> Result<(), Failure> {
    let sample = sample_file("fixtures/manual-shipping.bpmn")?;
    for extra in [
        "resolution=\"0\"",
        "resolution=\"-1\"",
        "resolution=\"NaN\"",
        "resolution=\"1e500\"",
        "resolution=\"96dpi\"",
        "dc:name=\"別\"",
        "unit=\"px\"",
        "resolution=\"\"",
    ] {
        let changed = sample.replace(
            "<bpmndi:BPMNDiagram ",
            &alloc::format!("<bpmndi:BPMNDiagram {extra} "),
        );
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    let multi=sample.replace("</bpmn:definitions>","<bpmndi:BPMNDiagram id=\"Other\"><bpmndi:BPMNPlane id=\"Another\" bpmnElement=\"Process_1\"/></bpmndi:BPMNDiagram></bpmn:definitions>");
    let (p, access) = super::inspect(multi.as_bytes())?;
    assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
    assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    Ok(())
}

#[test]
fn document_attributes_survive_edit_and_export() -> Result<(), Failure> {
    let text = sample_file("fixtures/attributed-shipping.bpmn")?;
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let info = p.definitions();
    assert_eq!(info.id(), Some(&key("Definitions_1")?));
    assert_eq!(info.name(), Some("倉庫 & 配送"));
    assert_eq!(info.exporter(), Some("Example Modeler"));
    assert_eq!(info.exporter_version(), Some("2.1"));
    assert_eq!(p.name(), Some("出荷手続"));
    let doc = p
        .renamed(&key("Task_1")?, Some("検品"))
        .map_err(Failure::Edit)?;
    let result = xml(&doc)?;
    assert_eq!(
        result,
        text.replace("urn:example:warehouse", "urn:neneflow:bpmn:1")
            .replace("在庫を照会", "検品")
    );
    assert_eq!(read_bpmn(result.as_bytes())?, doc);
    Ok(())
}

#[test]
fn document_attributes_distinguish_absent_empty_and_escaped_values() -> Result<(), Failure> {
    let sample = sample_file("fixtures/attributed-shipping.bpmn")?;
    let ext = sample
        .replace("Example Modeler", "")
        .replace("出荷手続", "出荷&#x9;&lt;&amp;&quot;確認&quot;")
        .replace("exporterVersion=\"2.1\"", "")
        .replace("id=\"Definitions_1\"", "id=\"D\"");
    let (doc, access) = super::inspect(ext.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(doc.definitions().exporter(), Some(""));
    assert_eq!(doc.definitions().exporter_version(), None);
    assert_eq!(doc.name(), Some("出荷\t<&\"確認\""));
    assert_eq!(read_bpmn(&write_bpmn(&doc)?)?, doc);
    Ok(())
}

#[test]
fn document_attributes_protect_duplicate_ids_and_vendor_details() -> Result<(), Failure> {
    let sample = sample_file("fixtures/attributed-shipping.bpmn")?;
    let duplicated = sample.replace("id=\"Definitions_1\"", "id=\"Task_1\"");
    assert!(super::inspect(duplicated.as_bytes()).is_err());
    for (a, b) in [
        ("exporter=", "vendor=\"private\" exporter="),
        ("isExecutable=\"false\"", "isExecutable=\"true\""),
        ("id=\"Definitions_1\"", "id=\"FlowDI_Diagram\""),
    ] {
        let changed = sample.replacen(a, b, 1);
        assert_ne!(changed, sample);
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn point_label_keeps_coordinates_and_follows_the_owner() -> Result<(), Failure> {
    let sample = sample_file("fixtures/labelled-shipping.bpmn")?
        .replace("width=\"94\" height=\"24\"", "width=\"0\" height=\"0\"")
        .replace("width=\"60\" height=\"24\"", "width=\"0\" height=\"0\"");
    let (p, access) = super::inspect(sample.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p.nodes()[1].label_bounds(), None);
    assert_eq!(p.flows()[1].label_bounds(), None);
    let moved = p
        .moved(&key("Gateway_1")?, 148., 188.)
        .map_err(Failure::Edit)?;
    let point = |label: &flow_domain::Label| {
        label
            .position
            .as_ref()
            .map(flow_domain::LabelPosition::dimensions)
    };
    assert_eq!(
        moved.nodes()[1].label().and_then(point),
        Some([44., 150., 0., 0.])
    );
    assert_eq!(
        moved.flows()[1].label().and_then(point),
        Some([184., 44., 0., 0.])
    );
    assert_eq!(read_bpmn(&write_bpmn(&moved)?)?, moved);
    Ok(())
}

#[test]
fn point_label_never_weakens_shape_or_dimension_checks() -> Result<(), Failure> {
    let s = sample_file("fixtures/labelled-shipping.bpmn")?;
    for (from, to) in [
        ("width=\"36\" height=\"36\"", "width=\"0\" height=\"0\""),
        ("width=\"76\" height=\"24\"", "width=\"76\" height=\"0\""),
        ("width=\"76\" height=\"24\"", "width=\"-1\" height=\"0\""),
        (
            "x=\"4\" y=\"230\" width=\"76\" height=\"24\"",
            "x=\"NaN\" y=\"230\" width=\"0\" height=\"0\"",
        ),
        (
            "</bpmndi:BPMNLabel>",
            "<dc:Bounds x=\"1\" y=\"1\" width=\"0\" height=\"0\"/></bpmndi:BPMNLabel>",
        ),
    ] {
        let changed = s.replacen(from, to, 1);
        assert_ne!(changed, s);
        assert!(super::inspect(changed.as_bytes()).is_err());
    }
    Ok(())
}

#[test]
fn label_bounds_import_move_and_save() -> Result<(), Failure> {
    let source = sample_file("fixtures/labelled-shipping.bpmn")?;
    let (p, access) = super::inspect(source.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(
        xml(&p)?,
        source.replace("urn:example:warehouse", "urn:neneflow:bpmn:1")
    );
    let g = key("Gateway_1")?;
    let moved = p.moved(&g, 148., 188.).map_err(Failure::Edit)?;
    assert_eq!(
        moved.nodes()[1].label_bounds().map(Bounds::center),
        Some((91., 162.))
    );
    assert_eq!(
        moved.flows()[1].label_bounds().map(Bounds::center),
        Some((214., 56.))
    );
    assert_eq!(read_bpmn(&write_bpmn(&moved)?)?, moved);
    Ok(())
}

#[test]
fn label_bounds_protect_styles_duplicates_and_bad_sizes() -> Result<(), Failure> {
    let source = sample_file("fixtures/labelled-shipping.bpmn")?;
    for (from, to) in [
        (
            "<bpmndi:BPMNLabel>",
            "<bpmndi:BPMNLabel labelStyle=\"font1\">",
        ),
        (
            "</bpmndi:BPMNLabel>",
            "<dc:Bounds x=\"1\" y=\"2\" width=\"4\" height=\"4\"/></bpmndi:BPMNLabel>",
        ),
        ("width=\"76\" height=\"24\"", "width=\"0\" height=\"24\""),
        (
            "</bpmndi:BPMNLabel>",
            "</bpmndi:BPMNLabel><bpmndi:BPMNLabel/>",
        ),
    ] {
        let input = source.replacen(from, to, 1);
        assert_ne!(input, source);
        if let Ok((p, _access)) = super::inspect(input.as_bytes()) {
            assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
        }
    }
    Ok(())
}

fn office() -> Result<Process, Failure> {
    let sample = sample_file("fixtures/office.bpmn")?;
    let (p, access) = super::inspect(sample.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    Ok(p)
}

#[test]
fn participant_preserves_membership_and_style() -> Result<(), Failure> {
    let p = office()?;
    let local = p.participant().ok_or(Failure::MissingDiagram)?;
    assert_eq!(local.name.as_deref(), Some("受付"));
    let label = local.label.as_ref().ok_or(Failure::MissingDiagram)?;
    assert_eq!(label.style.as_ref(), Some(&key("Caption")?));
    assert_eq!(label.bounds().map(Bounds::center), Some((36., 90.)));
    assert_eq!(p.lane_set_id(), Some(&key("Team")?));
    assert_eq!(p.lanes()[0].name(), "");
    assert_eq!(p.nodes()[0].name(), Some("注文\n確認"));
    let changed = p
        .renamed(&key("Check")?, Some("受付済み"))
        .map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&changed)?)?, changed);
    Ok(())
}

#[test]
fn participant_edit_lane_and_reserve_ids() -> Result<(), Failure> {
    let p = office()?;
    for id in ["Team", "Desk", "Office", "Caption"] {
        assert!(p.add_lane(key(id)?, "追加").is_err());
    }
    let more = p.add_lane(key("New")?, "次").map_err(Failure::Edit)?;
    let moved = more
        .shift_lane(&key("Row")?, false)
        .map_err(Failure::Edit)?;
    assert_eq!(moved.lanes()[1].name(), "");
    assert_eq!(read_bpmn(&write_bpmn(&moved)?)?, moved);
    let removed = p.removed(&key("Row")?).map_err(Failure::Edit)?;
    assert_eq!(removed.lane_set_id(), None);
    assert_eq!(read_bpmn(&write_bpmn(&removed)?)?, removed);
    Ok(())
}

#[test]
fn participant_supports_new_messages_before_process() -> Result<(), Failure> {
    let p = office()?;
    let pool = FlowNode::placed(
        key("Supplier")?,
        NodeKind::Pool,
        Some("仕入先"),
        NodeKind::Pool
            .initial_bounds(150., 350.)
            .map_err(|_| Failure::InvalidText)?,
    )
    .map_err(Failure::Edit)?;
    let other = FlowNode::placed(
        key("Receive")?,
        NodeKind::Task,
        Some("受取"),
        NodeKind::Task
            .initial_bounds(350., 115.)
            .map_err(|_| Failure::InvalidText)?,
    )
    .map_err(Failure::Edit)?;
    let changed = p
        .with_added_node(pool)
        .and_then(|d| d.with_added_node(other))
        .map_err(|_| Failure::InvalidId)?
        .with_connection(key("News")?, &key("Supplier")?, &key("Receive")?)
        .map_err(Failure::Edit)?
        .with_connection(key("Line")?, &key("Check")?, &key("Receive")?)
        .map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&changed)?)?, changed);
    Ok(())
}

#[test]
fn participant_protects_unsupported_external_data() -> Result<(), Failure> {
    let sample = sample_file("fixtures/office.bpmn")?;
    for (a, b) in [
        ("processRef=\"Order\"", "processRef=\"Wrong\""),
        ("bpmnElement=\"Office\"", "bpmnElement=\"Order\""),
        ("labelStyle=\"Caption\"", "labelStyle=\"Unknown\""),
        ("BPMN20.xsd", "Unknown.xsd"),
        ("targetNamespace=\"\"", "targetNamespace=\" \""),
        (
            "targetNamespace=\"\"",
            "targetNamespace=\"urn:neneflow:bpmn:2\"",
        ),
        ("isClosed=\"false\"", "isClosed=\"true\""),
        ("processType=\"None\"", "processType=\"Private\""),
        (
            "<extensionElements/>",
            "<extensionElements><data xmlns=\"urn:other\"/></extensionElements>",
        ),
        ("<flowNodeRef>Check", "<flowNodeRef>Unknown"),
    ] {
        let changed = sample.replacen(a, b, 1);
        assert_ne!(changed, sample);
        if let Ok((p, _)) = super::inspect(changed.as_bytes()) {
            assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
        }
    }
    Ok(())
}

fn check_shared_style(p: &Process) {
    let style = &p.styles()[0];
    assert_eq!(style.name(), Some("Arial"));
    assert_eq!(style.size(), Some("11"));
    assert_eq!(
        style.flags(),
        [Some(true), Some(false), Some(false), Some(false)]
    );
    assert_eq!(p.nodes()[0].label_style(), Some(style.id()));
    assert_eq!(p.flows()[2].label_style(), Some(style.id()));
}

#[test]
fn label_style_shared_across_edit_and_delete() -> Result<(), Failure> {
    let sample = sample_file("fixtures/styled-labels.bpmn")?;
    let (p, access) = super::inspect(sample.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    check_shared_style(&p);
    let changed = p.moved(&key("submit")?, 45., 30.).map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&changed)?)?, changed);
    let deleted = changed.removed(&key("submit")?).map_err(Failure::Edit)?;
    let content = xml(&deleted)?;
    assert_eq!(content.matches("labelStyle=").count(), 1);
    assert_eq!(deleted.styles(), p.styles());
    assert_eq!(read_bpmn(content.as_bytes())?, deleted);
    Ok(())
}

#[test]
fn label_style_protect_invalid_refs_and_fonts() -> Result<(), Failure> {
    let sample = sample_file("fixtures/styled-labels.bpmn")?;
    for (a, b) in [
        ("labelStyle=\"Task_4\"", "labelStyle=\"submit\""),
        ("id=\"Task_4\"", "id=\"limit\""),
        ("size=\"11\"", "size=\"NaN\""),
        ("size=\"11\"", "size=\"0\""),
        ("isBold=\"true\"", "isBold=\"other\""),
        ("name=\"Arial\"", "name=\"Arial\" color=\"red\""),
    ] {
        let changed = sample.replacen(a, b, 1);
        assert_ne!(changed, sample);
        if let Ok((p, _)) = super::inspect(changed.as_bytes()) {
            assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
        }
    }
    Ok(())
}

#[test]
fn model_order_restores_both_scopes_and_forward_references() -> Result<(), Failure> {
    let source = sample_file("fixtures/mixed-model.bpmn")?.replace("\r\n", "\n");
    let (p, access) = super::inspect(source.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(
        xml(&p)?,
        source.replace("urn:example:fulfilment", "urn:neneflow:bpmn:1")
    );
    let changed = p
        .renamed(&key("Task_1")?, Some("照合"))
        .map_err(Failure::Edit)?;
    assert_eq!(xml(&changed)?, xml(&p)?.replace("商品を検品", "照合"));
    assert_eq!(read_bpmn(&write_bpmn(&changed)?)?, changed);
    Ok(())
}

#[test]
fn model_order_cascade_and_append() -> Result<(), Failure> {
    let source = sample_file("fixtures/mixed-model.bpmn")?;
    let (p, _) = super::inspect(source.as_bytes())?;
    let removed = p.removed(&key("Task_1")?).map_err(Failure::Edit)?;
    let connected = removed
        .with_connection(key("Direct")?, &key("Start_2")?, &key("Task_2")?)
        .map_err(Failure::Edit)?;
    assert!(connected.model().iter().map(|m| m.id().as_str()).eq([
        "Start_1",
        "Flow_1",
        "SubProcess_1",
        "Start_2",
        "Task_2",
        "Flow_4",
        "End_2",
        "Direct",
        "Flow_5",
        "End_1"
    ]));
    assert_eq!(read_bpmn(&write_bpmn(&connected)?)?, connected);
    let deleted = connected
        .removed(&key("SubProcess_1")?)
        .map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&deleted)?)?, deleted);
    Ok(())
}

#[test]
fn model_order_preserves_xor_and_plane_independently() -> Result<(), Failure> {
    let sample = sample_file("fixtures/mixed-plane.bpmn")?;
    let line = "    <sequenceFlow id=\"enter\" sourceRef=\"submit\" targetRef=\"limit\"/>";
    let source = sample.replace(line, "").replace(
        "    <exclusiveGateway",
        &alloc::format!("{line}\n    <exclusiveGateway"),
    );
    let (p, access) = super::inspect(source.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let changed = p
        .with_outgoing(&key("limit")?, &[key("regular")?, key("route")?])
        .map_err(Failure::Edit)?;
    assert!(changed.model().iter().map(|i| i.id().as_str()).eq([
        "submit", "enter", "limit", "approve", "normal", "route", "regular"
    ]));
    assert!(changed.plane().map(|i| i.id().as_str()).eq([
        "submit", "regular", "enter", "limit", "normal", "route", "approve"
    ]));
    assert_eq!(read_bpmn(&write_bpmn(&changed)?)?, changed);
    Ok(())
}

#[test]
fn model_order_protects_unrecognized_schema_and_model_data() -> Result<(), Failure> {
    let sample = sample_file("fixtures/mixed-model.bpmn")?;
    for (a, b) in [
        ("BPMN20.xsd", "../BPMN20.xsd"),
        ("BPMN20.xsd", "file:///BPMN20.xsd"),
        ("id=\"Flow_1\"", "id=\"Flow_1\" other=\"42\""),
        ("targetRef=\"Task_1\"", "targetRef=\"End_1\""),
    ] {
        let changed = sample.replacen(a, b, 1);
        assert_ne!(changed, sample);
        if let Ok((p, _)) = super::inspect(changed.as_bytes()) {
            assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
        }
    }
    Ok(())
}

fn directed() -> Result<Process, Failure> {
    let source = sample_file("fixtures/directed-shipping.bpmn")?;
    let (p, access) = super::inspect(source.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    Ok(p)
}

#[test]
fn gateway_direction_defaults_and_mixed_after_reconnect() -> Result<(), Failure> {
    use flow_domain::GatewayDirection as D;
    let p = directed()?;
    assert_eq!(p.nodes()[1].direction(), Some(D::Diverging));
    assert_eq!(p.nodes()[4].direction(), Some(D::Converging));
    assert!(
        p.nodes()
            .iter()
            .filter(|n| n.kind().is_task())
            .all(|n| n.activity_defaults() == [true; 3])
    );
    let mixed = p
        .reconnected(&key("Flow_4")?, &key("Task_1")?, &key("Gateway_1")?)
        .map_err(Failure::Edit)?;
    assert_eq!(mixed.nodes()[1].direction(), Some(D::Mixed));
    assert_eq!(mixed.nodes()[4].direction(), Some(D::Unspecified));
    assert_eq!(read_bpmn(&write_bpmn(&mixed)?)?, mixed);
    Ok(())
}

#[test]
fn gateway_direction_handles_append_delete_and_unspecified() -> Result<(), Failure> {
    use flow_domain::GatewayDirection as D;
    let p = directed()?;
    let added = p
        .with_connection(key("Back")?, &key("Task_3")?, &key("Gateway_1")?)
        .map_err(Failure::Edit)?;
    assert_eq!(added.nodes()[1].direction(), Some(D::Mixed));
    let removed = added.removed(&key("Back")?).map_err(Failure::Edit)?;
    assert_eq!(removed.nodes()[1].direction(), Some(D::Diverging));
    let single = removed.removed(&key("Flow_3")?).map_err(Failure::Edit)?;
    assert_eq!(single.nodes()[1].direction(), Some(D::Unspecified));
    assert_eq!(read_bpmn(&write_bpmn(&single)?)?, single);
    Ok(())
}

#[test]
fn gateway_direction_protects_conflicts_and_nondefaults() -> Result<(), Failure> {
    let source = sample_file("fixtures/directed-shipping.bpmn")?;
    for (a, b) in [
        ("Diverging", "Converging"),
        ("Diverging", "Mixed"),
        ("Converging", "other"),
        ("startQuantity=\"1\"", "startQuantity=\"2\""),
        ("completionQuantity=\"1\"", "completionQuantity=\"0\""),
        ("isForCompensation=\"false\"", "isForCompensation=\"true\""),
        ("http://www.w3.org/2001/XMLSchema\"", "urn:custom\""),
    ] {
        let changed = source.replacen(a, b, 1);
        assert_ne!(changed, source);
        if let Ok((doc, _)) = super::inspect(changed.as_bytes()) {
            assert_eq!(write_bpmn(&doc), Err(Failure::ReviewOnly));
        }
    }
    Ok(())
}

#[test]
fn qualified_text_plane_and_split_cdata() -> Result<(), Failure> {
    let source = sample_file("fixtures/qualified-shipping.bpmn")?;
    let expected = sample_file("fixtures/explicit-shipping.bpmn")?;
    let (p, access) = super::inspect(source.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p, super::inspect(expected.as_bytes())?.0);
    assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    let scoped = source.replace(
        "<bpmn:outgoing>order:",
        "<bpmn:outgoing xmlns:z=\"urn:example:shipping\">z:",
    );
    assert_eq!(super::inspect(scoped.as_bytes())?.0, p);
    Ok(())
}

#[test]
fn qualified_participant_message_and_style() -> Result<(), Failure> {
    let sample = sample_file("fixtures/messages.bpmn")?;
    let qualified = sample
        .replace(
            "targetNamespace=\"urn:neneflow:bpmn:1\"",
            "xmlns:t=\"urn:order\" targetNamespace=\"urn:order\"",
        )
        .replace("processRef=\"", "processRef=\"t:")
        .replace(
            "sourceRef=\"Pool_1\" targetRef=\"Task_1\"",
            "sourceRef=\"t:Pool_1\" targetRef=\"t:Task_1\"",
        )
        .replace("bpmnElement=\"", "bpmnElement=\"t:");
    let (p, access) = super::inspect(qualified.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(xml(&p)?, sample.replace("\r\n", "\n"));
    let office_text = sample_file("fixtures/office.bpmn")?
        .replace(
            "targetNamespace=\"\"",
            "xmlns:x=\"urn:desk\" targetNamespace=\"urn:desk\"",
        )
        .replace("labelStyle=\"Caption\"", "labelStyle=\"x:Caption\"");
    assert_eq!(super::inspect(office_text.as_bytes())?.0, office()?);
    Ok(())
}

#[test]
fn qualified_refs_protect_foreign_and_idref_fields() -> Result<(), Failure> {
    let sample = sample_file("fixtures/qualified-shipping.bpmn")?;
    for (a, b) in [
        (
            "xmlns:order=\"urn:example:shipping\"",
            "xmlns:order=\"urn:other\"",
        ),
        ("bpmnElement=\"order:", "bpmnElement=\"missing:"),
        ("bpmnElement=\"order:", "bpmnElement=\"order:t:"),
        (
            "<bpmn:outgoing>",
            "<bpmn:outgoing xmlns:order=\"urn:foreign\">",
        ),
        ("<bpmn:incoming>order:", "<bpmn:incoming>bpmn:"),
        ("sourceRef=\"Start_1\"", "sourceRef=\"order:Start_1\""),
        ("targetRef=\"Gateway_1\"", "targetRef=\"order:Gateway_1\""),
        ("<bpmn:process ", "<bpmn:process order:data=\"value\" "),
        ("<bpmn:task ", "<order:note/><bpmn:task "),
    ] {
        let changed = sample.replacen(a, b, 1);
        assert_ne!(changed, sample);
        if let Ok((p, _)) = super::inspect(changed.as_bytes()) {
            assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
        }
    }
    Ok(())
}

#[test]
fn qualified_expression_binding_cannot_disappear() -> Result<(), Failure> {
    let sample = sample_file("fixtures/mixed-plane.bpmn")?.replace(
        "targetNamespace=",
        "xmlns:order=\"urn:flow:approval\" targetNamespace=",
    );
    assert_eq!(
        super::inspect(sample.as_bytes())?.1,
        crate::DocumentAccess::Import
    );
    let expression = sample.replace("amount &gt;=", "order<![CDATA[:]]>amount &gt;=");
    assert_ne!(expression, sample);
    let (p, access) = super::inspect(expression.as_bytes())?;
    assert_eq!(
        access,
        crate::DocumentAccess::ReadOnly(crate::ImportLimit::Extension)
    );
    assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    Ok(())
}

fn documented() -> Result<Process, Failure> {
    let source = sample_file("fixtures/documented-purchase.bpmn")?;
    let (p, access) = super::inspect(source.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    Ok(p)
}

#[test]
fn documentation_review_reports_only_changed_positions() -> Result<(), Failure> {
    let old = documented()?;
    let source = sample_file("fixtures/documented-purchase.bpmn")?
        .replace("発注", "通知")
        .replace("税込", "税抜")
        .replace("添付資料を確認", "領収書も確認");
    let (new, access) = super::inspect(source.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let report = comparison_report(&old, &new)?;
    assert_eq!(report.changes().count(), 3);
    assert_eq!(report.count(flow_review::ChangeKind::Documentation), 3);
    let text = alloc::format!("{}", report.without_layout());
    for expected in [
        "1. プロセスの説明文",
        "2. 経路の説明文",
        "3. 工程の説明文",
        "ID \"purchase\"",
        "ID \"route\"",
        "ID \"submit\"",
        "決裁\\n承認後に発注",
        "決裁\\n承認後に通知",
        "旧版　1件目　\"決裁基準は税込\"",
        "新版　1件目　\"決裁基準は税抜\"",
        "旧版　2件目　\"添付資料を確認\"",
        "新版　2件目　\"領収書も確認\"",
    ] {
        assert!(text.contains(expected), "{text}");
    }
    assert!(!text.contains("金額 < 0"));
    Ok(())
}

#[test]
fn documentation_review_distinguishes_order_metadata_and_absence() -> Result<(), Failure> {
    let old = documented()?;
    let source = sample_file("fixtures/documented-purchase.bpmn")?;
    let equivalent = source.replace("<![CDATA[金額 < 0 は不可]]>", "金額 &lt; 0 は不可");
    let (new, _) = super::inspect(equivalent.as_bytes())?;
    assert_eq!(comparison_report(&old, &new)?.changes().count(), 0);
    for (before, after, expected) in [
        ("Task_4", "Task_5", "ID \"Task_5\""),
        (" textFormat=\"text/plain\"", "", "text/plain 明示"),
        ("  購買", " 購買", "新版　1件目　\" 購買"),
        (
            "<documentation id=\"Empty\"/>",
            "",
            "旧版　1件目　\"\"　ID \"Empty\"\n   新版　1件目　記載なし",
        ),
    ] {
        let (other, _) = super::inspect(source.replace(before, after).as_bytes())?;
        let report = comparison_report(&old, &other)?;
        assert_eq!(report.count(flow_review::ChangeKind::Documentation), 1);
        assert!(alloc::format!("{report}").contains(expected));
    }
    let swapped = source
        .replace("      <documentation>添付資料を確認</documentation>", "")
        .replace(
            "<documentation id=\"Task_4\"",
            "<documentation>添付資料を確認</documentation><documentation id=\"Task_4\"",
        );
    let (other, _) = super::inspect(swapped.as_bytes())?;
    let report = comparison_report(&other, &old)?;
    assert_eq!(report.changes().count(), 1);
    let text = alloc::format!("{report}");
    assert!(text.contains("旧版　1件目　\"添付資料を確認\""));
    assert!(text.contains("新版　2件目　\"添付資料を確認\""));
    Ok(())
}

#[test]
fn documentation_review_does_not_pair_different_node_types() -> Result<(), Failure> {
    let old = documented()?;
    let source = sample_file("fixtures/documented-purchase.bpmn")?
        .replace("<task id=\"submit\"", "<userTask id=\"submit\"")
        .replace("</task>", "</userTask>")
        .replace("添付資料を確認", "領収書も確認");
    let (new, _) = super::inspect(source.as_bytes())?;
    let report = comparison_report(&old, &new)?;
    assert!(report.pending_count() > 0);
    assert_eq!(report.count(flow_review::ChangeKind::Documentation), 0);
    Ok(())
}

#[test]
fn documentation_keeps_blank_text_and_order() -> Result<(), Failure> {
    let p = documented()?;
    let notes = p.documentation(&key("submit")?);
    assert_eq!(notes.len(), 2);
    assert!(notes[0].explicit_plain);
    assert_eq!(&*notes[0].text, "金額 < 0 は不可");
    assert_eq!(&*notes[1].text, "添付資料を確認");
    assert_eq!(
        &*p.documentation(&key("purchase")?)[0].text,
        "  購買 & 決裁\n承認後に発注  "
    );
    assert!(p.documentation(&key("regular")?)[0].text.is_empty());
    assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    Ok(())
}

#[test]
fn documentation_survives_edit_and_follows_owner_removal() -> Result<(), Failure> {
    let p = documented()?;
    assert!(p.add_lane(key("Task_4")?, "照合").is_err());
    let task = key("submit")?;
    let changed = p
        .renamed(&task, Some("入力"))
        .and_then(|p| p.moved(&task, 60., 25.))
        .map_err(Failure::Edit)?;
    assert_eq!(changed.documentation(&task), p.documentation(&task));
    let removed = changed.removed(&key("limit")?).map_err(Failure::Edit)?;
    for id in ["limit", "route", "regular"] {
        assert!(removed.documentation(&key(id)?).is_empty());
    }
    assert_eq!(removed.documentation(&task), p.documentation(&task));
    assert_eq!(read_bpmn(&write_bpmn(&removed)?)?, removed);
    Ok(())
}

#[test]
fn documentation_protects_unknown_content_and_duplicate_ids() -> Result<(), Failure> {
    let sample = sample_file("fixtures/documented-purchase.bpmn")?;
    for (a, b) in [
        ("text/plain", "text/html"),
        ("id=\"Empty\"", "id=\"Guide\""),
        ("id=\"Task_4\"", "id=\"submit\""),
        ("<documentation>", "<documentation custom=\"note\">"),
        ("添付資料", "<item xmlns=\"urn:custom\"/>添付資料"),
        ("添付資料", "<!-- note -->添付資料"),
        ("添付資料", "<documentation/>添付資料"),
    ] {
        let changed = sample.replacen(a, b, 1);
        assert_ne!(changed, sample);
        if let Ok((p, _)) = super::inspect(changed.as_bytes()) {
            assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
        }
    }
    Ok(())
}

#[test]
fn documentation_nested_scope_keeps_own_text() -> Result<(), Failure> {
    let source = sample_file("fixtures/subprocess.bpmn")?
        .replace(
            "name=\"出荷準備\">",
            "name=\"出荷準備\"><bpmn:documentation>準備</bpmn:documentation>",
        )
        .replace(
            "name=\"商品を検品\"/>",
            "name=\"商品を検品\"><bpmn:documentation>点検</bpmn:documentation></bpmn:userTask>",
        );
    let (p, access) = super::inspect(source.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(&*p.documentation(&key("Task_1")?)[0].text, "点検");
    let sub = key("SubProcess_1")?;
    assert_eq!(&*p.documentation(&sub)[0].text, "準備");
    let changed = p.removed(&sub).map_err(Failure::Edit)?;
    assert!(!xml(&changed)?.contains("documentation"));
    Ok(())
}

fn optional_labels() -> Result<Process, Failure> {
    let sample = sample_file("fixtures/optional-label.bpmn")?;
    let (p, access) = super::inspect(sample.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    Ok(p)
}

#[test]
fn optional_label_no_invented_position() -> Result<(), Failure> {
    let p = optional_labels()?;
    let task = &p.nodes()[0];
    assert_eq!(task.label_bounds(), None);
    assert_eq!(task.label_style(), Some(&key("Caption")?));
    assert!(p.add_lane(key("Task_3")?, "衝突").is_err());
    let moved = p.moved(task.id(), 240., 120.).map_err(Failure::Edit)?;
    assert_eq!(moved.nodes()[0].label(), task.label());
    assert_eq!(read_bpmn(&write_bpmn(&moved)?)?, moved);
    let deleted = p.removed(task.id()).map_err(Failure::Edit)?;
    assert!(!xml(&deleted)?.contains("Task_3"));
    assert_eq!(deleted.styles(), p.styles());
    Ok(())
}

fn ordered_lane() -> Result<Process, Failure> {
    let sample = sample_file("fixtures/uneven-lanes.bpmn")?
        .replace("<flowNodeRef>Check", "<flowNodeRef>Copy</flowNodeRef><flowNodeRef>Check")
        .replace("<task id=\"Approve\"", "<task id=\"Copy\" name=\"写し\"/><task id=\"Approve\"")
        .replace("</bpmndi:BPMNPlane>", "<bpmndi:BPMNShape id=\"copy_di\" bpmnElement=\"Copy\"><dc:Bounds x=\"340\" y=\"80\" width=\"100\" height=\"60\"/></bpmndi:BPMNShape></bpmndi:BPMNPlane>");
    let (p, access) = super::inspect(sample.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    Ok(p)
}

#[test]
fn lane_member_order_survives_swap_and_deletion() -> Result<(), Failure> {
    let p = ordered_lane()?;
    let row = key("Row")?;
    let copy = key("Copy")?;
    let check = key("Check")?;
    assert_eq!(p.nodes()[0].id(), &check);
    assert_eq!(p.lane_refs(&row), &[copy.clone(), check.clone()]);
    let swapped = p.shift_lane(&row, false).map_err(Failure::Edit)?;
    assert_eq!(swapped.lane_refs(&row), p.lane_refs(&row));
    let removed = swapped.removed(&copy).map_err(Failure::Edit)?;
    assert_eq!(removed.lane_refs(&row), &[check]);
    assert_eq!(read_bpmn(&write_bpmn(&removed)?)?, removed);
    Ok(())
}

#[test]
fn lane_member_order_appends_transfer_and_placement() -> Result<(), Failure> {
    let p = ordered_lane()?;
    let row = key("Row")?;
    let review = key("Review")?;
    let copy = key("Copy")?;
    let check = key("Check")?;
    let moved = p.moved(&check, 340., 300.).map_err(Failure::Edit)?;
    assert_eq!(moved.lane_refs(&review), &[key("Approve")?, check.clone()]);
    assert_eq!(moved.lane_refs(&row), core::slice::from_ref(&copy));
    let back = moved.moved(&check, 170., 80.).map_err(Failure::Edit)?;
    assert_eq!(back, p);
    let new = FlowNode::placed(
        key("New")?,
        NodeKind::Task,
        Some("手続"),
        NodeKind::Task
            .initial_bounds(340., 300.)
            .map_err(|_| Failure::InvalidText)?,
    )
    .map_err(Failure::Edit)?;
    let added = p.with_added_node(new).map_err(|_| Failure::InvalidId)?;
    assert_eq!(added.lane_refs(&review), &[key("Approve")?, key("New")?]);
    assert_eq!(added.lane_refs(&row), p.lane_refs(&row));
    assert_eq!(read_bpmn(&write_bpmn(&added)?)?, added);
    Ok(())
}

#[test]
fn edge_refs_follow_reconnection_and_lane_set_removal() -> Result<(), Failure> {
    let sample = sample_file("fixtures/edge-references.bpmn")?;
    let (doc, access) = super::inspect(sample.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(doc.lane_set_name(), Some("担当 & 審査"));
    assert_eq!(read_bpmn(&write_bpmn(&doc)?)?, doc);
    let p = doc
        .reconnected(&key("Go")?, &key("Approve")?, &key("Check")?)
        .map_err(Failure::Edit)?;
    let encoded = xml(&p)?;
    assert!(
        encoded.contains("sourceElement=\"FlowDI_S_Approve\" targetElement=\"FlowDI_S_Check\"")
    );
    assert_eq!(read_bpmn(encoded.as_bytes())?, p);
    let one = p.removed(&key("Row")?).map_err(Failure::Edit)?;
    assert_eq!(one.lane_set_name(), doc.lane_set_name());
    let none = one.removed(&key("Review")?).map_err(Failure::Edit)?;
    assert_eq!(none.lane_set_name(), None);
    assert_eq!(read_bpmn(&write_bpmn(&none)?)?, none);
    Ok(())
}

#[test]
fn edge_refs_allow_single_end_and_point_alias() -> Result<(), Failure> {
    let sample = sample_file("fixtures/edge-references.bpmn")?.replace(
        "xsi:type=\"dc:Point\"",
        "xmlns:p=\"http://www.omg.org/spec/DD/20100524/DC\" xsi:type=\"p:Point\"",
    );
    for (drop, source) in [
        (" sourceElement=\"local:task_di\"", false),
        (" targetElement=\"approve_di\"", true),
    ] {
        let changed = sample.replace(drop, "");
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        let (a, b) = p.flows()[0].shape_refs();
        assert_eq!((a.is_some(), b.is_some()), (source, !source));
        assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    }
    Ok(())
}

#[test]
fn edge_refs_protect_unresolved_reversed_and_unknown_types() -> Result<(), Failure> {
    let sample = sample_file("fixtures/edge-references.bpmn")?;
    for (a, b) in [
        ("local:task_di", "approve_di"),
        ("local:task_di", "FlowDI_S_Check"),
        ("local:task_di", "other:task_di"),
        ("targetElement=\"approve_di\"", "targetElement=\"Check\""),
        ("targetElement=\"approve_di\"", "targetElement=\"missing\""),
        ("dc:Point", "di:Point"),
        ("dc:Point", "dc:Bounds"),
        ("dc:Point", ":Point"),
        ("xsi:type", "type"),
        ("sourceElement", "local:sourceElement"),
        ("id=\"task_di\"", "id=\"go_di\""),
    ] {
        let changed = sample.replacen(a, b, 1);
        assert_ne!(changed, sample);
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)), "{b}");
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

fn reversed_lanes() -> Result<Process, Failure> {
    let sample = sample_file("fixtures/uneven-lanes.bpmn")?;
    let top = sample
        .find("<lane id=\"Row\"")
        .ok_or(Failure::InvalidText)?;
    let lower = sample
        .find("<lane id=\"Review\"")
        .ok_or(Failure::InvalidText)?;
    let end = sample.find("</laneSet>").ok_or(Failure::InvalidText)?;
    let reversed = [
        &sample[..top],
        &sample[lower..end],
        &sample[top..lower],
        &sample[end..],
    ]
    .concat();
    let (p, access) = super::inspect(reversed.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    Ok(p)
}

fn lane_ids(p: &Process) -> Vec<&str> {
    p.declared_lanes().map(|l| l.id().as_str()).collect()
}

#[test]
fn lane_declaration_order_is_independent_of_geometry() -> Result<(), Failure> {
    let p = reversed_lanes()?;
    assert_eq!(lane_ids(&p), ["Review", "Row"]);
    assert_eq!(p.lanes()[0].id().as_str(), "Row");
    assert_eq!(p.lane_of(&p.nodes()[0]), Some(&p.lanes()[0]));
    let row = key("Row")?;
    let swapped = p.shift_lane(&row, false).map_err(Failure::Edit)?;
    assert_eq!(lane_ids(&swapped), ["Row", "Review"]);
    let loaded = read_bpmn(&write_bpmn(&swapped)?)?;
    assert_eq!(loaded, swapped);
    assert_eq!(loaded.shift_lane(&row, true).map_err(Failure::Edit)?, p);
    Ok(())
}

#[test]
fn lane_declaration_order_after_add_and_removal() -> Result<(), Failure> {
    let p = reversed_lanes()?
        .add_lane(key("Extra")?, "追加")
        .map_err(Failure::Edit)?;
    assert_eq!(lane_ids(&p), ["Review", "Row", "Extra"]);
    for (drop, expected) in [
        ("Row", ["Review", "Extra"]),
        ("Review", ["Row", "Extra"]),
        ("Extra", ["Review", "Row"]),
    ] {
        let removed = p.removed(&key(drop)?).map_err(Failure::Edit)?;
        assert_eq!(lane_ids(&removed), expected);
        assert_eq!(read_bpmn(&write_bpmn(&removed)?)?, removed);
    }
    Ok(())
}

#[test]
fn child_lane_keeps_parent_and_order_across_shift_and_rename() -> Result<(), Failure> {
    let input = sample_file("fixtures/child-lanes.bpmn")?;
    let (p, access) = super::inspect(input.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let parent = p.lane_parent().ok_or(Failure::InvalidText)?;
    assert_eq!(parent.lane.name(), "営業");
    assert_eq!(parent.child_name.as_deref(), Some("担当"));
    let review = key("Review")?;
    let moved = p
        .renamed(&review, Some("照合"))
        .and_then(|doc| doc.shift_lane(&review, true))
        .map_err(Failure::Edit)?;
    assert_eq!(moved.lane_parent(), Some(parent));
    assert_eq!(moved.lanes()[0].name(), "照合");
    assert_eq!(moved.lane_refs(&review), &[key("Approve")?]);
    let bytes = write_bpmn(&moved)?;
    assert_eq!(read_bpmn(&bytes)?, moved);
    assert!(moved.removed(&review).is_err());
    assert!(moved.add_lane(key("More")?, "増設").is_err());
    Ok(())
}

#[test]
fn child_lane_protects_mixed_or_uneven_hierarchy() -> Result<(), Failure> {
    let input = sample_file("fixtures/child-lanes.bpmn")?;
    for (from, to) in [
        (
            r#"x="-20" y="40" width="500""#,
            r#"x="-20" y="40" width="510""#,
        ),
        (r#"width="500" height="420""#, r#"width="500" height="400""#),
        ("<childLaneSet ", r#"<childLaneSet xsi:type="dc:tLaneSet" "#),
        (
            "<childLaneSet ",
            r#"<flowNodeRef>Check</flowNodeRef><childLaneSet "#,
        ),
        ("</childLaneSet>", "</childLaneSet><childLaneSet/>"),
        ("</laneSet>", r#"<lane id="Other"/></laneSet>"#),
        (
            "</flowNodeRef></lane>",
            "</flowNodeRef><childLaneSet/></lane>",
        ),
        ("<flowNodeRef>Check", "<flowNodeRef>Approve"),
    ] {
        let sample = input.replace(from, to);
        assert_ne!(sample, input);
        let (p, access) = super::inspect(sample.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn vertical_pool_preserves_orientation_and_blocks_row_insertion() -> Result<(), Failure> {
    let text = sample_file("fixtures/vertical-pool.bpmn")?;
    for value in ["false", "0"] {
        let input = text.replace(
            r#"isHorizontal="false""#,
            &alloc::format!("isHorizontal=\"{value}\""),
        );
        let (p, access) = super::inspect(input.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        assert_eq!(p.participant().and_then(|n| n.horizontal), Some(false));
        assert_eq!(
            p.add_lane(key("Row")?, "担当"),
            Err(DiagramRejection::InvalidLane)
        );
        let edited = p
            .renamed(&key("Check")?, Some("内容確認"))
            .map_err(Failure::Edit)?;
        let saved = xml(&edited)?;
        assert!(saved.contains(r#"bpmnElement="Desk" isHorizontal="false""#));
        assert_eq!(read_bpmn(saved.as_bytes())?, edited);
    }
    Ok(())
}

#[test]
fn vertical_pool_unknown_orientation_is_protected() -> Result<(), Failure> {
    let text = sample_file("fixtures/vertical-pool.bpmn")?;
    for value in ["no", "False", "", "2"] {
        let input = text.replace(
            r#"isHorizontal="false""#,
            &alloc::format!("isHorizontal=\"{value}\""),
        );
        let (p, access) = super::inspect(input.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn orientation_omission_follows_shape_across_rename_and_reorder() -> Result<(), Failure> {
    let input =
        sample_file("fixtures/uneven-lanes.bpmn")?.replacen(r#" isHorizontal="true""#, "", 2);
    let (doc, access) = super::inspect(input.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert!(doc.participant().is_some_and(|p| p.horizontal.is_none()));
    assert!(!doc.lanes()[0].explicit_horizontal());
    assert!(doc.lanes()[1].explicit_horizontal());
    let row = key("Row")?;
    let changed = doc
        .renamed(&row, Some("処理"))
        .and_then(|p| p.shift_lane(&row, false))
        .map_err(Failure::Edit)?;
    let saved = xml(&changed)?;
    assert_eq!(saved.matches("isHorizontal").count(), 1);
    assert!(saved.contains(r#"bpmnElement="Review" isHorizontal="true""#));
    assert_eq!(read_bpmn(saved.as_bytes())?, changed);
    let added = changed
        .add_lane(key("Extra")?, "完了")
        .map_err(Failure::Edit)?;
    assert_eq!(xml(&added)?.matches("isHorizontal").count(), 2);
    Ok(())
}

#[test]
fn orientation_omission_preserves_unnamed_lane_and_protects_vertical() -> Result<(), Failure> {
    let input = sample_file("fixtures/office.bpmn")?.replace(r#" isHorizontal="true""#, "");
    let (doc, access) = super::inspect(input.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert!(!xml(&doc)?.contains("isHorizontal"));
    for target in ["Desk", "Row"] {
        let attr = alloc::format!("bpmnElement=\"{target}\"");
        for value in ["false", "0", "True", ""] {
            let changed = input.replace(&attr, &alloc::format!("{attr} isHorizontal=\"{value}\""));
            let (p, access) = super::inspect(changed.as_bytes())?;
            assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
            assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
        }
    }
    Ok(())
}

#[test]
fn uneven_lane_shift_keeps_gap_members_and_labels() -> Result<(), Failure> {
    let sample = sample_file("fixtures/uneven-lanes.bpmn")?;
    let (doc, access) = super::inspect(sample.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(read_bpmn(&write_bpmn(&doc)?)?, doc);
    let row = key("Row")?;
    let review = key("Review")?;
    let p = doc.shift_lane(&review, true).map_err(Failure::Edit)?;
    assert_eq!(doc.shift_lane(&row, false).map_err(Failure::Edit)?, p);
    assert_swapped_rows(&p, &review, &row);
    assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    assert_eq!(p.shift_lane(&review, false).map_err(Failure::Edit)?, doc);
    Ok(())
}

fn assert_swapped_rows(p: &Process, review: &ElementId, row: &ElementId) {
    for (lane, (id, y, h, ly)) in p
        .lanes()
        .iter()
        .zip([(review, 40., 240., 120.), (row, 300., 160., 350.)])
    {
        assert_eq!(lane.id(), id);
        assert_eq!((lane.bounds().origin().y(), lane.bounds().height()), (y, h));
        assert_eq!(
            lane.label()
                .and_then(flow_domain::Label::bounds)
                .map(|b| b.origin().y()),
            Some(ly)
        );
    }
    assert_eq!(p.nodes()[0].bounds().map(|b| b.origin().y()), Some(340.));
    assert_eq!(p.nodes()[1].bounds().map(|b| b.origin().y()), Some(120.));
    assert_eq!(
        p.flows()[0]
            .layout()
            .map(|e| (e.points()[0].y(), e.points()[1].y())),
        Some((340., 180.))
    );
}

#[test]
fn uneven_lane_rejects_conflicting_geometry() -> Result<(), Failure> {
    let sample = sample_file("fixtures/uneven-lanes.bpmn")?;
    for changed in [
        sample.replace("y=\"220\"", "y=\"190\""),
        sample.replace("430\" height=\"240", "440\" height=\"240"),
        sample.replace("y=\"220\"", "y=\"350\""),
    ] {
        assert_ne!(changed, sample);
        let (doc, access) = super::inspect(changed.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert!(write_bpmn(&doc).is_err());
    }
    Ok(())
}

#[test]
fn optional_label_lane_follows_rename_and_shift() -> Result<(), Failure> {
    let p = optional_labels()?;
    let lane = key("Row")?;
    let changed = p
        .renamed(&lane, Some("入力"))
        .map_err(Failure::Edit)?
        .add_lane(key("Other")?, "他")
        .and_then(|p| p.shift_lane(&lane, false))
        .map_err(Failure::Edit)?;
    assert!(changed.lanes()[1].label().is_some());
    assert!(changed.lanes()[0].label().is_none());
    assert_eq!(read_bpmn(&write_bpmn(&changed)?)?, changed);
    Ok(())
}

#[test]
fn optional_label_edges_without_bounds_and_old_protection() -> Result<(), Failure> {
    let sample = sample_file("fixtures/mixed-plane.bpmn")?;
    let extended = sample.replacen(
        "</bpmndi:BPMNEdge>",
        "<bpmndi:BPMNLabel/></bpmndi:BPMNEdge>",
        1,
    );
    let (doc, access) = super::inspect(extended.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert!(doc.flows()[2].label().is_some());
    assert_eq!(read_bpmn(&write_bpmn(&doc)?)?, doc);
    let original = xml(&purchase()?)?;
    let extra = original.replacen(
        "</bpmndi:BPMNShape>",
        "<bpmndi:BPMNLabel/></bpmndi:BPMNShape>",
        1,
    );
    let (p, access) = super::inspect(extra.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert!(xml(&p)?.contains("<bpmndi:BPMNLabel/>"));
    Ok(())
}

#[test]
fn optional_label_bad_ids_extensions_and_executable_are_protected() -> Result<(), Failure> {
    let sample = sample_file("fixtures/optional-label.bpmn")?;
    for (a, b) in [
        ("id=\"Task_3\"", "id=\"Desk\""),
        ("id=\"Task_3\"", "id=\"OwnerLabel\""),
        (
            "<bpmndi:BPMNLabel/>",
            "<bpmndi:BPMNLabel/><bpmndi:BPMNLabel/>",
        ),
        (
            "<bpmndi:BPMNLabel/>",
            "<bpmndi:BPMNLabel labelStyle=\"Unknown\"/>",
        ),
        ("<bpmndi:BPMNLabel/>", "<bpmndi:BPMNLabel custom=\"test\"/>"),
        ("isExecutable=\"false\"", "isExecutable=\"true\""),
    ] {
        let changed = sample.replacen(a, b, 1);
        assert_ne!(changed, sample);
        if let Ok((p, _)) = super::inspect(changed.as_bytes()) {
            assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
        }
    }
    Ok(())
}

const BPSIM_DECL: &str = r#"xmlns:bpsim="http://www.bpsim.org/schemas/1.0""#;

#[test]
fn bpsim_namespace_survives_edit_and_native_reopen() -> Result<(), Failure> {
    let base = sample_file("fixtures/inclusive.bpmn")?;
    let text = base.replace(
        "<bpmn:definitions ",
        &alloc::format!("<bpmn:definitions {BPSIM_DECL} "),
    );
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let changed = p
        .renamed(&key("Task_1")?, Some("Email"))
        .map_err(Failure::Edit)?;
    let saved = xml(&changed)?;
    assert_eq!(saved.matches(BPSIM_DECL).count(), 1);
    assert_eq!(
        super::inspect(saved.as_bytes())?,
        (changed, crate::DocumentAccess::Native)
    );
    let (plain, _access) = super::inspect(base.as_bytes())?;
    assert!(!xml(&plain)?.contains("bpsim"));
    Ok(())
}

#[test]
fn bpsim_namespace_protects_extensions_and_rebinding() -> Result<(), Failure> {
    let base = sample_file("fixtures/inclusive.bpmn")?;
    let text = base.replace(
        "<bpmn:definitions ",
        &alloc::format!("<bpmn:definitions {BPSIM_DECL} "),
    );
    for changed in [
        text.replace("schemas/1.0", "schemas/2.0"),
        text.replace("xmlns:bpsim=", "xmlns:vendor="),
        text.replace("<bpmn:task ", r#"<bpmn:task bpsim:key="x" "#),
        text.replace("<bpmn:task ", "<bpsim:extra/><bpmn:task "),
        text.replace(
            "<bpmn:task ",
            r#"<bpmn:task xmlns:bpsim="http://www.omg.org/spec/BPMN/20100524/MODEL" "#,
        ),
        base.replace("<bpmn:task ", &alloc::format!("<bpmn:task {BPSIM_DECL} ")),
    ] {
        assert_ne!(changed, text);
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn modeler_platform_alias_and_edit() -> Result<(), Failure> {
    let source = sample_file("fixtures/modeler-office.bpmn")?;
    let (p, access) = super::inspect(source.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p.definitions().execution_platform(), Some("Camunda Cloud"));
    assert_eq!(p.definitions().execution_platform_version(), Some("8.4.0"));
    let edited = p
        .renamed(&key("Check")?, Some("受付"))
        .map_err(Failure::Edit)?;
    let out = xml(&edited)?;
    assert!(out.contains("modeler:executionPlatform=\"Camunda Cloud\""));
    assert_eq!(read_bpmn(out.as_bytes())?, edited);
    Ok(())
}

#[test]
fn modeler_platform_omission_and_escaping() -> Result<(), Failure> {
    let source = sample_file("fixtures/modeler-office.bpmn")?;
    for (before, after, platform, version) in [
        (
            "m:executionPlatform=\"Camunda Cloud\"",
            "",
            None,
            Some("8.4.0"),
        ),
        (
            "m:executionPlatformVersion=\"8.4.0\"",
            "",
            Some("Camunda Cloud"),
            None,
        ),
        ("8.4.0", "", Some("Camunda Cloud"), Some("")),
        (
            "Camunda Cloud",
            "A &amp; &quot;B&quot;",
            Some("A & \"B\""),
            Some("8.4.0"),
        ),
    ] {
        let input = source.replace(before, after);
        let (p, access) = super::inspect(input.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        assert_eq!(p.definitions().execution_platform(), platform);
        assert_eq!(p.definitions().execution_platform_version(), version);
        assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    }
    Ok(())
}

#[test]
fn modeler_platform_protects_other_extensions() -> Result<(), Failure> {
    let source = sample_file("fixtures/modeler-office.bpmn")?;
    for (a, b) in [
        ("schema/modeler/1.0", "schema/modeler/2.0"),
        ("m:executionPlatform=", "executionPlatform="),
        (
            "m:executionPlatform=",
            "m:future=\"yes\" m:executionPlatform=",
        ),
        ("isExecutable=\"false\"", "isExecutable=\"true\""),
        ("<task ", "<task m:executionPlatform=\"tool\" "),
        ("<task ", "<m:taskData/><task "),
    ] {
        let changed = source.replacen(a, b, 1);
        assert_ne!(changed, source);
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

fn mixed_plane() -> Result<Process, Failure> {
    let sample = sample_file("fixtures/mixed-plane.bpmn")?;
    let (p, access) = super::inspect(sample.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    Ok(p)
}

#[test]
fn plane_order_is_independent_of_gateway_priority() -> Result<(), Failure> {
    let p = mixed_plane()?;
    assert_eq!(p.nodes()[1].explicit_marker(), Some(true));
    assert!(p.plane().map(|element| element.id().as_str()).eq([
        "submit", "regular", "enter", "limit", "normal", "route", "approve"
    ]));
    assert!(
        p.flows()
            .iter()
            .map(|f| f.id().as_str())
            .eq(["enter", "route", "regular"])
    );
    assert!(p.flows()[2].is_default());
    let xml = xml(&p)?;
    assert_eq!(xml.matches("isMarkerVisible=\"true\"").count(), 1);
    assert_eq!(read_bpmn(xml.as_bytes())?, p);
    Ok(())
}

#[test]
fn plane_order_survives_cascade_and_append() -> Result<(), Failure> {
    let p = mixed_plane()?
        .removed(&key("normal")?)
        .map_err(Failure::Edit)?;
    let task = FlowNode::placed(
        key("next")?,
        NodeKind::Task,
        Some("次"),
        Bounds::new(10., 250., 138., 76.).map_err(|_| Failure::InvalidText)?,
    )
    .map_err(Failure::Edit)?;
    let p = p
        .with_added_node(task)
        .map_err(|_| Failure::InvalidId)?
        .with_connection(key("line")?, &key("approve")?, &key("next")?)
        .map_err(Failure::Edit)?;
    assert!(p.plane().map(|element| element.id().as_str()).eq([
        "submit", "enter", "limit", "route", "approve", "next", "line"
    ]));
    assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    Ok(())
}

#[test]
fn exclusive_marker_preserves_omission_and_visibility() -> Result<(), Failure> {
    let sample = sample_file("fixtures/mixed-plane.bpmn")?;
    for (attr, expected) in [
        ("", None),
        (" isMarkerVisible=\"0\"", Some(false)),
        (" isMarkerVisible=\"false\"", Some(false)),
        (" isMarkerVisible=\"1\"", Some(true)),
    ] {
        let changed = sample.replace(" isMarkerVisible=\"true\"", attr);
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        let node = &p.nodes()[1];
        assert_eq!(node.kind(), NodeKind::Exclusive);
        assert_eq!(node.explicit_marker(), expected);
        assert_eq!(node.marker_visible(), expected != Some(false));
        let edit = p.renamed(node.id(), Some("判定")).map_err(Failure::Edit)?;
        assert_eq!(read_bpmn(&write_bpmn(&edit)?)?, edit);
    }
    Ok(())
}

#[test]
fn plane_order_protects_wrong_markers_and_references() -> Result<(), Failure> {
    let sample = sample_file("fixtures/mixed-plane.bpmn")?;
    for (a, b) in [
        ("isMarkerVisible=\"true\"", "isMarkerVisible=\"no\""),
        (
            "bpmnElement=\"normal\"",
            "bpmnElement=\"normal\" isMarkerVisible=\"false\"",
        ),
        (
            "bpmnElement=\"normal\"",
            "bpmnElement=\"normal\" isMarkerVisible=\"true\"",
        ),
        ("bpmnElement=\"normal\"", "bpmnElement=\"submit\""),
        ("bpmnElement=\"normal\"", "bpmnElement=\"unknown\""),
        ("id=\"edge_route\"", "id=\"edge_enter\""),
    ] {
        let changed = sample.replacen(a, b, 1);
        assert_ne!(changed, sample);
        if let Ok((p, _)) = super::inspect(changed.as_bytes()) {
            assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
        }
    }
    Ok(())
}

fn explicit_sample() -> Result<Process, Failure> {
    let sample = sample_file("fixtures/explicit-shipping.bpmn")?;
    let (p, access) = super::inspect(sample.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(
        xml(&p)?,
        sample.replace("urn:example:warehouse", "urn:neneflow:bpmn:1")
    );
    Ok(p)
}

#[test]
fn explicit_links_follow_reconnections_and_removals() -> Result<(), Failure> {
    let p = explicit_sample()?;
    let (a, b, g) = (key("Task_1")?, key("Task_2")?, key("Gateway_1")?);
    let (x, y) = (key("Flow_2")?, key("Flow_3")?);
    assert_eq!(p.outgoing_refs(&g), [y.clone(), x.clone()]);
    let next = p.reconnected(&x, &g, &b).map_err(Failure::Edit)?;
    assert!(next.incoming_refs(&a).is_empty());
    assert_eq!(next.incoming_refs(&b), [y.clone(), x.clone()]);
    assert_eq!(read_bpmn(&write_bpmn(&next)?)?, next);
    let moved = next.reconnected(&y, &a, &b).map_err(Failure::Edit)?;
    assert_eq!(moved.outgoing_refs(&a), [key("Flow_4")?, y]);
    let removed = moved.removed(&x).map_err(Failure::Edit)?;
    assert!(removed.outgoing_refs(&g).is_empty());
    let added = removed
        .with_connection(key("new")?, &a, &b)
        .map_err(Failure::Edit)?;
    assert_eq!(added.incoming_refs(&b), [key("Flow_3")?, key("new")?]);
    let deleted = added.removed(&a).map_err(Failure::Edit)?;
    assert!(deleted.incoming_refs(&b).is_empty());
    assert_eq!(read_bpmn(&write_bpmn(&deleted)?)?, deleted);
    Ok(())
}

#[test]
fn explicit_links_reject_mismatch_and_protect_metadata() -> Result<(), Failure> {
    let sample = sample_file("fixtures/explicit-shipping.bpmn")?;
    for (from, to) in [
        ("incoming>Flow_1", "incoming>Flow_2"),
        ("outgoing>Flow_3", "outgoing>Flow_2"),
        ("incoming>Flow_1", "incoming>missing"),
        ("<bpmn:incoming>Flow_4</bpmn:incoming>", ""),
        ("<bpmn:incoming>Flow_1", "<bpmn:incoming><bpmn:task/>Flow_1"),
    ] {
        let bad = sample.replacen(from, to, 1);
        assert!(
            matches!(super::inspect(bad.as_bytes()), Err(Failure::Xml(_))),
            "{from}"
        );
    }
    let extra = sample.replacen("<bpmn:incoming>", r#"<bpmn:incoming custom="keep">"#, 1);
    assert!(matches!(
        super::inspect(extra.as_bytes())?.1,
        crate::DocumentAccess::ReadOnly(_)
    ));
    Ok(())
}

#[test]
fn explicit_links_keep_exclusive_priority_separate() -> Result<(), Failure> {
    let source = xml(&purchase()?)?.replacen(
        "<bpmn:outgoing>D",
        "<bpmn:incoming> B </bpmn:incoming><bpmn:outgoing>D",
        1,
    );
    let (p, access) = super::inspect(source.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p.incoming_refs(&key("判定")?), [key("B")?]);
    assert!(
        xml(&p)?
            .contains("<bpmn:outgoing>D</bpmn:outgoing>\n      <bpmn:outgoing>C</bpmn:outgoing>")
    );
    Ok(())
}

fn shipping_sample() -> Result<String, Failure> {
    sample_file("fixtures/parallel-shipping.bpmn")
}

#[test]
fn definition_review_calls_and_store() -> Result<(), Failure> {
    for (file, from, kind, remaining) in [
        ("global-calls", "承認 &amp; 確認", "共通ユーザータスク", 0),
        ("global-calls", "記録", "共通タスク", 0),
        // ADR 0128 の注釈と関連の入力診断2件。データ要素と共通定義は含めない。
        ("store-refs", "配送データベース", "データストア", 2),
    ] {
        let sample = sample_file(&alloc::format!("fixtures/{file}.bpmn"))?
            .replace(r#"calledElement="Archive""#, r#"calledElement="Approval""#);
        let changed = sample.replace(&alloc::format!(r#"name="{from}""#), r#"name="改訂後""#);
        let (old, _) = super::inspect(sample.as_bytes())?;
        let (new, access) = super::inspect(changed.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        assert_eq!(new, read_bpmn(&write_bpmn(&new)?)?);
        let report = comparison_report(&old, &new)?;
        assert_eq!(
            report.count(flow_review::ChangeKind::Definition),
            1,
            "{kind}"
        );
        assert_eq!(report.new_limits().unsupported_model(), remaining, "{kind}");
        assert_eq!(report.changes().count(), 1);
        let text = alloc::format!("{}", report.without_layout());
        assert!(text.contains(&alloc::format!("新版　{kind}　")));
        assert!(text.contains("共通タスク・データストアの定義"));
        assert!(text.contains("改訂後"));
    }
    Ok(())
}

#[test]
fn definition_review_unused_and_reordered() -> Result<(), Failure> {
    let sample = sample_file("fixtures/global-calls.bpmn")?
        .replace(r#"calledElement="Archive""#, r#"calledElement="Approval""#);
    let tag = r#"<bpmn:globalTask id="Archive" name="記録"/>"#;
    let (old, _) = super::inspect(sample.as_bytes())?;
    let moved = sample
        .replace(tag, "")
        .replace("<bpmn:process ", &alloc::format!("{tag}<bpmn:process "));
    let (reordered, _) = super::inspect(moved.as_bytes())?;
    assert_eq!(comparison_report(&old, &reordered)?.changes().count(), 0);
    for other in ["", r#"<bpmn:globalUserTask id="Archive" name="記録"/>"#] {
        let (new, _) = super::inspect(sample.replace(tag, other).as_bytes())?;
        let report = comparison_report(&old, &new)?;
        assert_eq!(report.pending_count(), 1);
        assert_eq!(report.changes().count(), 1);
    }
    Ok(())
}

#[test]
fn trigger_review_reports_shared_definition_once() -> Result<(), Failure> {
    for (file, from, to, kind, value) in [
        (
            "message-refs",
            "注文 &amp; 確認",
            "新しい注文",
            "メッセージ",
            "新しい注文",
        ),
        ("signal", "依頼 &amp; 変更", "受付済", "シグナル", "受付済"),
        ("error-events", "E-504", "E-503", "エラー", "E-503"),
        (
            "escalation",
            r#" escalationCode="E-01""#,
            "",
            "エスカレーション",
            "コード指定なし",
        ),
        (
            "escalation",
            r#"name="要確認" escalationCode="E-01""#,
            r#"name="" escalationCode="""#,
            "エスカレーション",
            "コード \"\"",
        ),
    ] {
        let src = sample_file(&alloc::format!("fixtures/{file}.bpmn"))?;
        let (old, _) = super::inspect(src.as_bytes())?;
        let (new, _) = super::inspect(src.replace(from, to).as_bytes())?;
        let report = comparison_report(&old, &new)?;
        assert_eq!(
            report.count(flow_review::ChangeKind::Definition),
            1,
            "{file}"
        );
        let remaining = if file == "message-refs" { 2 } else { 0 };
        assert_eq!(report.new_limits().unsupported_model(), remaining, "{file}");
        assert_eq!(report.changes().count(), 1, "{file}");
        let text = alloc::format!("{}", report.without_layout());
        assert!(text.contains(&alloc::format!("新版　{kind}　")));
        assert!(text.contains(value));
    }
    Ok(())
}

#[test]
fn trigger_review_declaration_order_and_unmatched_ids() -> Result<(), Failure> {
    let sample = sample_file("fixtures/message-refs.bpmn")?;
    let (old, _) = super::inspect(sample.as_bytes())?;
    let notice = r#"<bpmn:message id="Notice" name="確認"/>"#;
    let moved = sample.replace(notice, "").replace(
        "</bpmn:definitions>",
        &alloc::format!("{notice}</bpmn:definitions>"),
    );
    let (reordered, _) = super::inspect(moved.as_bytes())?;
    assert_eq!(comparison_report(&old, &reordered)?.changes().count(), 0);
    for replacement in ["", r#"<bpmn:signal id="Notice" name="確認"/>"#] {
        let (changed, _) = super::inspect(sample.replace(notice, replacement).as_bytes())?;
        for report in [
            comparison_report(&old, &changed)?,
            comparison_report(&changed, &old)?,
        ] {
            assert_eq!(report.pending_count(), 1);
            assert_eq!(report.changes().count(), 1);
            let text = alloc::format!("{report}");
            assert!(text.contains("Notice"));
            assert!(text.contains(if replacement.is_empty() {
                "定義なし"
            } else {
                "シグナル　"
            }));
        }
    }
    Ok(())
}

#[test]
fn trigger_review_distinguishes_reference_from_definition() -> Result<(), Failure> {
    use flow_review::{ChangeKind, Origin, ReviewRejection, ReviewSession, review_flows};
    let src = sample_file("fixtures/partner-waits.bpmn")?;
    let (old, _) = super::inspect(src.as_bytes())?;
    let changed = src
        .replace(
            "<bpmn:messageFlow ",
            r#"<bpmn:messageFlow messageRef="Answer" "#,
        )
        .replace(
            r#"id="Answer" name="回答""#,
            r#"id="Answer" name="納品回答""#,
        );
    let (new, _) = super::inspect(changed.as_bytes())?;
    let report = comparison_report(&old, &new)?;
    assert_eq!(report.count(ChangeKind::Definition), 1);
    assert_eq!(report.count(ChangeKind::MessageRef), 1);
    assert_eq!(report.changes().count(), 2);
    let def = old.root_definitions().0[0].clone();
    let duplicate = old.clone().with_roots(vec![def.clone()], vec![def]);
    let mut session = ReviewSession::<(), ()>::empty();
    assert_eq!(
        review_flows(&session.begin(), &old, &duplicate, Origin::ConfirmedSame),
        Err(ReviewRejection::DuplicateDefinitionId)
    );
    Ok(())
}

#[test]
fn message_flow_ref_round_trip_and_compare() -> Result<(), Failure> {
    let sample = sample_file("fixtures/partner-waits.bpmn")?
        .replace(
            "<bpmn:definitions ",
            r#"<bpmn:definitions xmlns:m="urn:example:wait" "#,
        )
        .replace(
            "<bpmn:collaboration ",
            r#"<bpmn:message id="Alternative"/><bpmn:collaboration "#,
        );
    let text = sample.replace(
        "<bpmn:messageFlow ",
        r#"<bpmn:messageFlow messageRef="m:Answer" "#,
    );
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let answer = key("Answer")?;
    let flow = p
        .flows()
        .iter()
        .find(|f| f.is_message())
        .ok_or(Failure::InvalidId)?;
    assert_eq!(flow.message_ref(), Some(&answer));
    let q = p
        .renamed(&key("Dispatch")?, Some("回答通知"))
        .map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&q)?)?, q);
    assert_eq!(xml(&q)?.matches(r#"messageRef="Answer""#).count(), 2);
    for (input, value) in [
        (sample, "指定なし"),
        (text.replace("m:Answer", "Alternative"), "Alternative"),
    ] {
        let (r, access) = super::inspect(input.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        assert_eq!(read_bpmn(&write_bpmn(&r)?)?, r);
        check_message_flow_diff(&p, &r, value)?;
    }
    Ok(())
}

fn check_message_flow_diff(p: &Process, r: &Process, value: &str) -> Result<(), Failure> {
    use flow_review::ChangeKind;
    for report in [comparison_report(p, r)?, comparison_report(r, p)?] {
        assert_eq!(report.count(ChangeKind::MessageRef), 1);
        assert_eq!(report.changes().count(), 1);
        let summary = alloc::format!("{}", report.without_layout());
        for s in ["メッセージフローの参照先", "Dispatch", "Answer", value] {
            assert!(summary.contains(s), "{s}");
        }
    }
    Ok(())
}

#[test]
fn message_flow_ref_reconnect_keeps_reference() -> Result<(), Failure> {
    let text = sample_file("fixtures/messages.bpmn")?
        .replace(
            "<bpmn:process ",
            r#"<bpmn:message id="Order"/><bpmn:process "#,
        )
        .replacen(
            "<bpmn:messageFlow ",
            r#"<bpmn:messageFlow messageRef="Order" "#,
            1,
        );
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let q = p
        .reconnected(&key("Flow_1")?, &key("Pool_1")?, &key("Task_2")?)
        .map_err(Failure::Edit)?;
    let saved = read_bpmn(&write_bpmn(&q)?)?;
    assert_eq!(saved, q);
    assert_eq!(
        saved
            .flows()
            .iter()
            .filter_map(SequenceFlow::message_ref)
            .collect::<Vec<_>>(),
        [&key("Order")?]
    );
    Ok(())
}

#[test]
fn message_flow_ref_protects_bad_bindings() -> Result<(), Failure> {
    let src = sample_file("fixtures/partner-waits.bpmn")?.replace(
        "<bpmn:definitions ",
        r#"<bpmn:definitions xmlns:m="urn:other" "#,
    );
    for (tag, reference) in [
        ("messageFlow", "m:Answer"),
        ("messageFlow", "Deadline"),
        ("messageFlow", "Missing"),
        ("messageFlow", ""),
        ("sequenceFlow", "Answer"),
    ] {
        let input = src.replacen(
            &alloc::format!("<bpmn:{tag} "),
            &alloc::format!(r#"<bpmn:{tag} messageRef="{reference}" "#),
            1,
        );
        let (p, access) = super::inspect(input.as_bytes())?;
        assert!(
            matches!(access, crate::DocumentAccess::ReadOnly(_)),
            "{tag} {reference}"
        );
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn message_refs_share_local_definition_after_edit() -> Result<(), Failure> {
    let text = sample_file("fixtures/message-refs.bpmn")?
        .replace(
            "<bpmn:definitions ",
            r#"<bpmn:definitions xmlns:m="urn:example:shipping" "#,
        )
        .replacen(r#"messageRef="Order""#, r#"messageRef="m:Order""#, 1);
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let order = key("Order")?;
    assert_eq!(p.nodes()[1].message_ref(), Some(&order));
    assert_eq!(p.nodes()[3].message_ref(), Some(&order));
    assert_eq!(p.message_ids().count(), 2);
    assert_eq!(p.root_definitions().0.len(), 2);
    let changed = p.removed(&key("Receive")?).map_err(Failure::Edit)?;
    let bytes = write_bpmn(&changed)?;
    let saved = core::str::from_utf8(&bytes).map_err(|_| Failure::InvalidText)?;
    assert_eq!(saved.matches(r#"messageRef="Order""#).count(), 1);
    assert!(saved.contains("注文 &amp; 確認"));
    assert_eq!(read_bpmn(&bytes)?, changed);
    Ok(())
}

#[test]
fn message_refs_reject_wrong_targets_and_foreign_namespaces() -> Result<(), Failure> {
    let text = sample_file("fixtures/message-refs.bpmn")?.replace(
        "<bpmn:definitions ",
        r#"<bpmn:definitions xmlns:m="urn:foreign" "#,
    );
    for reference in [
        "Task_1", "Task_3", "Stage", "Waiting", "Unknown", "m:Order", "",
    ] {
        let changed = text.replacen(
            r#"messageRef="Order""#,
            &alloc::format!("messageRef=\"{reference}\""),
            1,
        );
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert!(
            matches!(access, crate::DocumentAccess::ReadOnly(_)),
            "{reference}"
        );
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    let duplicate = text.replace(r#"id="Notice""#, r#"id="Order""#);
    assert!(super::inspect(duplicate.as_bytes()).is_err());
    Ok(())
}

#[test]
fn message_refs_protect_extra_attributes_and_children() -> Result<(), Failure> {
    let text = sample_file("fixtures/message-refs.bpmn")?;
    for changed in [
        text.replace("<bpmn:message ", r#"<bpmn:message itemRef="Stage" "#),
        text.replace(
            r#"name="確認"/>"#,
            r#"name="確認"><bpmn:documentation>x</bpmn:documentation></bpmn:message>"#,
        ),
        text.replace(
            "<bpmn:messageEventDefinition ",
            r#"<bpmn:messageEventDefinition operationRef="Other" "#,
        ),
    ] {
        assert_ne!(changed, text);
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn intermediate_event_connection_edit_and_id_roundtrip() -> Result<(), Failure> {
    use flow_domain::IntermediateEvent as E;
    let text = sample_file("fixtures/intermediate.bpmn")?;
    let (p, access) = super::inspect(text.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    for (index, event) in [(1, E::MessageCatch), (3, E::MessageThrow), (4, E::Throw)] {
        let n = &p.nodes()[index];
        assert_eq!(n.kind(), NodeKind::Intermediate(event));
        assert!(n.kind().can_start_flow() && n.kind().can_end_flow());
        assert_eq!(p.incoming_refs(n.id()).len(), 1);
        assert_eq!(p.outgoing_refs(n.id()).len(), 1);
    }
    assert_eq!(
        p.nodes()[1].event_id().map(ElementId::as_str),
        Some("Task_1")
    );
    assert_eq!(p.nodes()[3].event_id(), None);
    Ok(())
}

#[test]
fn intermediate_rename_preserves_definition_and_blocks_conditions() -> Result<(), Failure> {
    let text = sample_file("fixtures/intermediate.bpmn")?;
    let (p, _access) = super::inspect(text.as_bytes())?;
    assert_eq!(
        p.check_flow_condition(&p.flows()[1]),
        Err(DiagramRejection::InvalidCondition)
    );
    let changed = p
        .renamed(&key("Receive")?, Some("注文受付"))
        .map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&changed)?)?, changed);
    Ok(())
}

#[test]
fn intermediate_unsupported_definitions_are_protected() -> Result<(), Failure> {
    let text = sample_file("fixtures/intermediate.bpmn")?;
    let d = "<bpmn:messageEventDefinition id=\"Task_1\"/>";
    for other in [
        "",
        "<bpmn:compensateEventDefinition/>",
        "<bpmn:messageEventDefinition messageRef=\"missing\"/>",
        "<bpmn:messageEventDefinition/><bpmn:messageEventDefinition/>",
        "<bpmn:messageEventDefinition/><bpmn:signalEventDefinition/>",
    ] {
        let changed = text.replace(d, other);
        assert_ne!(changed, text);
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert!(
            matches!(access, crate::DocumentAccess::ReadOnly(_)),
            "{other}"
        );
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    for changed in [
        text.replace("Task_1", "Task_3"),
        text.replace("targetRef=\"Send\"", "targetRef=\"Task_1\""),
    ] {
        assert!(super::inspect(changed.as_bytes()).is_err());
    }
    Ok(())
}

#[test]
fn script_task_text_escapes_and_reopens() -> Result<(), Failure> {
    for (body, expected) in [
        ("", None),
        ("<bpmn:script/>", Some("")),
        ("<bpmn:script>  </bpmn:script>", Some("  ")),
        (
            "<bpmn:script>\n\tA &lt; B &amp; C\n</bpmn:script>",
            Some("\n\tA < B & C\n"),
        ),
        (
            "<bpmn:script><![CDATA[合計 < 100]]> &amp; <![CDATA[在庫 > 0]]></bpmn:script>",
            Some("合計 < 100 & 在庫 > 0"),
        ),
    ] {
        let p = script_sample(body)?;
        let node = &p.nodes()[5];
        assert_eq!(node.kind(), NodeKind::ScriptTask);
        assert_eq!(node.script_format(), Some("text/plain"));
        assert_eq!(node.script_body(), expected);
        let q = p
            .renamed(node.id(), Some("金額を計算"))
            .map_err(Failure::Edit)?;
        assert_eq!(read_bpmn(&write_bpmn(&q)?)?, q);
    }
    Ok(())
}

fn script_input(body: &str) -> Result<String, Failure> {
    Ok(sample_file("fixtures/manual-shipping.bpmn")?.replace(r#"<bpmn:manualTask id="Task_3" name="箱に詰める"/>"#,&alloc::format!(r#"<bpmn:scriptTask id="Task_3" name="集計" scriptFormat="text/plain">{body}</bpmn:scriptTask>"#)))
}

fn script_sample(body: &str) -> Result<Process, Failure> {
    let (p, access) = super::inspect(script_input(body)?.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import, "{body}");
    Ok(p)
}

#[test]
fn script_task_review_format_body_and_empty() -> Result<(), Failure> {
    let absent = script_sample("")?;
    let empty = script_sample("<bpmn:script/>")?;
    let text = script_sample("<bpmn:script>A\nB</bpmn:script>")?;
    let input = script_input("<bpmn:script>A\nB</bpmn:script>")?
        .replace(r#" scriptFormat="text/plain""#, "");
    let (plain, access) = super::inspect(input.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    for (old, new, reason, value) in [
        (&absent, &empty, "本文", "本文指定なし"),
        (&empty, &text, "本文", "A\\nB"),
        (&text, &plain, "形式", "形式指定なし"),
    ] {
        let report = comparison_report(old, new)?;
        assert_eq!(report.pending_count(), 1);
        let summary = alloc::format!("{}", report.without_layout());
        assert!(summary.contains(&alloc::format!("スクリプトの{reason}が変わりました")));
        assert!(summary.contains(value));
    }
    Ok(())
}

#[test]
fn script_task_blocks_extra_content() -> Result<(), Failure> {
    for body in [
        "<bpmn:script/><bpmn:script/>",
        "<bpmn:script>前<bpmn:documentation>本文</bpmn:documentation>後</bpmn:script>",
        r#"<bpmn:script extra="yes">本文</bpmn:script>"#,
        r#"<bpmn:script><extra xmlns="urn:other"/></bpmn:script>"#,
        "<bpmn:script>前<!--説明-->後</bpmn:script>",
    ] {
        let src = script_input(body)?;
        if let Ok((p, access)) = super::inspect(src.as_bytes()) {
            assert!(
                matches!(access, crate::DocumentAccess::ReadOnly(_)),
                "{body}"
            );
            assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
        }
    }
    Ok(())
}

#[test]
fn business_rule_task_round_trip_and_compare() -> Result<(), Failure> {
    let plain = activity_split("businessRuleTask")?;
    let (old, _) = super::inspect(plain.as_bytes())?;
    for value in [
        "##unspecified",
        "##WebService",
        "urn:example:credit",
        "https://example.org/rule",
    ] {
        let text = plain.replace(
            "<bpmn:businessRuleTask ",
            &alloc::format!(
                r#"<bpmn:businessRuleTask implementation="{value}" isForCompensation="0" "#
            ),
        );
        let (p, access) = super::inspect(text.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        let node = p
            .nodes()
            .iter()
            .find(|n| n.kind() == NodeKind::BusinessRuleTask)
            .ok_or(Failure::InvalidId)?;
        assert_eq!(node.implementation(), Some(value));
        let q = p
            .renamed(node.id(), Some("与信を判定"))
            .map_err(Failure::Edit)?;
        assert_eq!(read_bpmn(&write_bpmn(&q)?)?, q);
        check_business_rule_diff(&old, &p, value)?;
    }
    Ok(())
}

fn check_business_rule_diff(old: &Process, new: &Process, value: &str) -> Result<(), Failure> {
    let report = comparison_report(old, new)?;
    if value == "##unspecified" {
        assert_eq!(report.changes().count(), 0);
    } else {
        let text = alloc::format!("{}", report.without_layout());
        assert_eq!(report.pending_count(), 1);
        for label in ["業務ルールタスク", "実装方式", "##unspecified", value] {
            assert!(text.contains(label), "{label}");
        }
    }
    Ok(())
}

#[test]
fn business_rule_task_protects_unknown_implementation_and_extensions() -> Result<(), Failure> {
    let source = sample_file("fixtures/manual-shipping.bpmn")?;
    let src = source.replace("manualTask", "businessRuleTask");
    let (p, _) = super::inspect(src.as_bytes())?;
    let (other, _) = super::inspect(source.as_bytes())?;
    assert_eq!(comparison_report(&p, &other)?.pending_count(), 1);
    for attr in [
        r###"implementation="##Other""###,
        r#"implementation="bad uri""#,
        r#"implementation="""#,
        r#"decisionRef="d""#,
    ] {
        let input = src.replace(
            "<bpmn:businessRuleTask ",
            &alloc::format!("<bpmn:businessRuleTask {attr} "),
        );
        let (protected, _) = super::inspect(input.as_bytes())?;
        assert_eq!(write_bpmn(&protected), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn manual_task_keeps_type_with_or_without_name() -> Result<(), Failure> {
    let sample = sample_file("fixtures/manual-shipping.bpmn")?;
    let (p, access) = super::inspect(sample.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(p.nodes()[5].kind(), NodeKind::ManualTask);
    let packed = p
        .renamed(&key("Task_3")?, Some("梱包する"))
        .map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&packed)?)?, packed);
    let bare = sample.replace(" name=\"箱に詰める\"", "");
    let (unnamed, access) = super::inspect(bare.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(unnamed.nodes()[5].name(), None);
    assert_eq!(read_bpmn(&write_bpmn(&unnamed)?)?, unnamed);
    Ok(())
}

#[test]
fn manual_task_protects_unknown_content() -> Result<(), Failure> {
    let sample = sample_file("fixtures/manual-shipping.bpmn")?;
    for changed in [
        sample.replace("<bpmn:manualTask ", "<bpmn:manualTask extra=\"1\" "),
        sample.replace(
            "箱に詰める\"/>",
            "箱に詰める\"><bpmn:performer id=\"Who\"/></bpmn:manualTask>",
        ),
    ] {
        let (doc, access) = super::inspect(changed.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert_eq!(write_bpmn(&doc), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn typed_tasks_round_trip_and_import_with_existing_ids() -> Result<(), Failure> {
    let sample = sample_file("fixtures/task-shipping.bpmn")?;
    let p = read_bpmn(sample.as_bytes())?;
    assert_eq!(p.nodes().len(), 7);
    assert_eq!(p.flows().len(), 7);
    for (index, id, kind) in [
        (2, "Task_1", NodeKind::ServiceTask),
        (3, "Task_2", NodeKind::UserTask),
        (5, "Task_3", NodeKind::Task),
    ] {
        assert_eq!(p.nodes()[index].id().as_str(), id);
        assert_eq!(p.nodes()[index].kind(), kind);
    }
    let ext = sample.replace("urn:neneflow:bpmn:1", "urn:example:shipping");
    let (imported, access) = super::inspect(ext.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    assert_eq!(imported, p);
    assert_eq!(xml(&imported)?, sample);
    let changed = p
        .renamed(&key("Task_2")?, Some("承認 & 確認"))
        .map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&changed)?)?, changed);
    Ok(())
}

#[test]
fn unnamed_tasks_from_xml_keep_absence_until_named() -> Result<(), Failure> {
    let sample = sample_file("fixtures/task-shipping.bpmn")?
        .replace("urn:neneflow:bpmn:1", "urn:example:shipping");
    for (task, name) in [
        ("Task_1", "在庫を照会"),
        ("Task_2", "与信を承認"),
        ("Task_3", "出荷する"),
    ] {
        let input = sample.replace(&alloc::format!(" name=\"{name}\""), "");
        assert_ne!(input, sample);
        let (p, access) = super::inspect(input.as_bytes())?;
        assert_eq!(access, crate::DocumentAccess::Import);
        let id = key(task)?;
        let native = xml(&p)?;
        assert_eq!(
            native,
            input.replace("urn:example:shipping", "urn:neneflow:bpmn:1")
        );
        let loaded = read_bpmn(native.as_bytes())?;
        let named = loaded.renamed(&id, Some(name)).map_err(Failure::Edit)?;
        assert_eq!(
            xml(&named)?,
            sample.replace("urn:example:shipping", "urn:neneflow:bpmn:1")
        );
        assert_eq!(
            named.renamed(&id, None),
            Err(DiagramRejection::TaskNameRequired)
        );
    }
    Ok(())
}

#[test]
fn unnamed_tasks_without_xml_are_invalid_drafts() -> Result<(), Failure> {
    let task = FlowNode::new(key("Task")?, NodeKind::Task, None).with_bounds(
        NodeKind::Task
            .initial_bounds(0., 0.)
            .map_err(|_| Failure::MissingDiagram)?,
    );
    assert_eq!(
        write_bpmn(&blank()?.with_nodes(vec![task])),
        Err(Failure::Edit(DiagramRejection::TaskNameRequired))
    );
    Ok(())
}

#[test]
fn task_implementation_keeps_default_presence_and_effective_value() -> Result<(), Failure> {
    for (file, tag, default) in [
        ("task-shipping", "userTask", "##unspecified"),
        ("task-shipping", "serviceTask", "##WebService"),
        ("message-tasks", "sendTask", "##WebService"),
        ("message-tasks", "receiveTask", "##WebService"),
    ] {
        let src = sample_file(&alloc::format!("fixtures/{file}.bpmn"))?;
        let (old, _) = super::inspect(src.as_bytes())?;
        for value in ["##WebService", "##unspecified", "urn:example:stock"] {
            let attr = alloc::format!(r#"implementation="{value}""#);
            let text = src.replacen(
                &alloc::format!("<bpmn:{tag} "),
                &alloc::format!("<bpmn:{tag} {attr} "),
                1,
            );
            let (new, access) = super::inspect(text.as_bytes())?;
            assert_eq!(access, crate::DocumentAccess::Import);
            assert_eq!(xml(&new)?.matches(&attr).count(), 1);
            assert_eq!(read_bpmn(&write_bpmn(&new)?)?, new);
            verify_implementation_change(&old, &new, default, value)?;
        }
    }
    Ok(())
}

fn verify_implementation_change(
    old: &Process,
    new: &Process,
    default: &str,
    value: &str,
) -> Result<(), Failure> {
    let report = comparison_report(old, new)?;
    assert_eq!(report.changes().count(), usize::from(default != value));
    if default != value {
        let text = alloc::format!("{}", report.without_layout());
        assert!(text.contains(default) && text.contains(value));
        assert_eq!(report.pending_count(), 1);
    }
    Ok(())
}

#[test]
fn task_implementation_protects_non_applicable_types() -> Result<(), Failure> {
    let src = sample_file("fixtures/manual-shipping.bpmn")?;
    for tag in ["manualTask", "task", "parallelGateway"] {
        let text = src.replace(
            "<bpmn:manualTask ",
            &alloc::format!(r#"<bpmn:{tag} implementation="urn:example:stock" "#),
        );
        let (p, _) = super::inspect(text.as_bytes())?;
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    Ok(())
}

#[test]
fn typed_tasks_protect_external_details_and_require_shapes() -> Result<(), Failure> {
    use crate::{DocumentAccess, ImportLimit as L};
    let sample = sample_file("fixtures/task-shipping.bpmn")?
        .replace("urn:neneflow:bpmn:1", "urn:example:shipping");
    for (from, to, reason) in [
        (
            "<bpmn:serviceTask ",
            r#"<bpmn:serviceTask operationRef="Service" "#,
            L::Attribute,
        ),
        (
            r#"name="与信を承認"/>"#,
            r#"name="与信を承認"><bpmn:potentialOwner id="Owner_1"/></bpmn:userTask>"#,
            L::Structure,
        ),
        (r#" name="在庫を照会""#, r#" name="""#, L::EditRules),
        (r#" name="在庫を照会""#, r#" name="　""#, L::EditRules),
    ] {
        let changed = sample.replacen(from, to, 1);
        let (p, access) = super::inspect(changed.as_bytes())?;
        assert_eq!(access, DocumentAccess::ReadOnly(reason));
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    let missing = sample.replacen(
        "<bpmn:task ",
        r#"<bpmn:userTask id="other"/><bpmn:task "#,
        1,
    );
    assert_eq!(
        super::inspect(missing.as_bytes()),
        Err(Failure::MissingDiagram)
    );
    Ok(())
}

#[test]
fn parallel_shipping_round_trip() -> Result<(), Failure> {
    let text = shipping_sample()?;
    let p = read_bpmn(text.as_bytes())?;
    assert_eq!(xml(&p)?, text);
    assert_eq!(
        p.nodes()
            .iter()
            .filter(|n| n.kind() == NodeKind::Parallel)
            .count(),
        2
    );
    let (fork, join) = (key("Gateway_1")?, key("Gateway_2")?);
    assert_eq!(p.flows().iter().filter(|f| f.source() == &fork).count(), 2);
    assert_eq!(p.flows().iter().filter(|f| f.target() == &join).count(), 2);
    assert!(
        p.flows()
            .iter()
            .all(|f| matches!(f.origin(), FlowSource::Node(_)))
    );
    let named = p
        .renamed(&join, Some("両方 & 確認"))
        .map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&named)?)?, named);
    Ok(())
}

#[test]
fn parallel_explicit_refs_are_not_silently_dropped() -> Result<(), Failure> {
    let text = shipping_sample()?.replace("urn:neneflow:bpmn:1", "urn:example");
    let extra = text.replacen(
        r#"<bpmn:parallelGateway id="Gateway_1"/>"#,
        concat!(
            r#"<bpmn:parallelGateway id="Gateway_1">"#,
            "<bpmn:incoming>Flow_1</bpmn:incoming>",
            "<bpmn:outgoing>Flow_2</bpmn:outgoing>",
            "<bpmn:outgoing>Flow_3</bpmn:outgoing>",
            "</bpmn:parallelGateway>"
        ),
        1,
    );
    let (p, access) = super::inspect(extra.as_bytes())?;
    assert_eq!(access, crate::DocumentAccess::Import);
    let saved = xml(&p)?;
    assert!(saved.contains("<bpmn:incoming>Flow_1</bpmn:incoming>"));
    assert_eq!(read_bpmn(saved.as_bytes())?, p);
    Ok(())
}

#[test]
fn parallel_external_import() -> Result<(), Failure> {
    use crate::DocumentAccess;
    let text = shipping_sample()?;
    let external = text.replace("urn:neneflow:bpmn:1", "urn:example");
    assert_eq!(
        super::inspect(external.as_bytes())?.1,
        DocumentAccess::Import
    );
    let declared = text.replacen(
        "parallelGateway ",
        "parallelGateway gatewayDirection=\"Diverging\" ",
        1,
    );
    assert!(read_bpmn(declared.as_bytes()).is_err());
    let (p, access) = super::inspect(declared.as_bytes())?;
    assert_eq!(access, DocumentAccess::Import);
    assert!(xml(&p)?.contains("gatewayDirection=\"Diverging\""));
    Ok(())
}

#[test]
fn parallel_external_protection() -> Result<(), Failure> {
    use crate::DocumentAccess;
    let text = shipping_sample()?;
    for attribute in [
        "default=\"Flow_2\"",
        "gatewayDirection=\"Converging\"",
        "gatewayDirection=\"Future\"",
    ] {
        let extra = text.replacen(
            "parallelGateway ",
            &alloc::format!("parallelGateway {attribute} "),
            1,
        );
        assert!(read_bpmn(extra.as_bytes()).is_err());
        assert!(matches!(
            super::inspect(extra.as_bytes())?.1,
            DocumentAccess::ReadOnly(_)
        ));
    }
    let invalid = text.replacen(
        r#"targetRef="Task_1"/>"#,
        r#"targetRef="Task_1"><bpmn:conditionExpression>x</bpmn:conditionExpression></bpmn:sequenceFlow>"#,
        1,
    );
    assert_eq!(
        read_bpmn(invalid.as_bytes()),
        Err(Failure::Edit(DiagramRejection::InvalidCondition))
    );
    assert!(matches!(
        super::inspect(invalid.as_bytes())?.1,
        DocumentAccess::ReadOnly(crate::ImportLimit::EditRules)
    ));
    Ok(())
}

#[test]
fn v1_fixture_stays_readable_and_byte_stable() -> Result<(), Failure> {
    let mut bytes = Vec::new();
    let result =
        File::open("fixtures/draft-v1.bpmn").and_then(|mut file| file.read_to_end(&mut bytes));
    assert!(result.is_ok());
    let p = read_bpmn(&bytes)?;
    assert_eq!(p.nodes()[1].name(), Some("申請 & 確認"));
    assert_eq!(write_bpmn(&p)?, bytes);
    let next = p
        .renamed(&key("Task_1")?, Some("変更後"))
        .map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&next)?)?, next);
    Ok(())
}

#[test]
fn input_and_output_have_the_same_byte_limit() -> Result<(), Failure> {
    let bytes = vec![0; super::MAX_BYTES + 1];
    assert_eq!(read_bpmn(&bytes), Err(Failure::TooLarge));
    let mut nodes = Vec::new();
    for n in 1..=6 {
        let b = NodeKind::Task
            .initial_bounds(0., 0.)
            .map_err(|_| Failure::MissingDiagram)?;
        nodes.push(
            FlowNode::new(
                key(&alloc::format!("Task_{n}"))?,
                NodeKind::Task,
                Some("\"".repeat(crate::xml_boundary::VALUE)),
            )
            .with_bounds(b),
        );
    }
    assert_eq!(
        write_bpmn(&blank()?.with_nodes(nodes)),
        Err(Failure::TooLarge)
    );
    Ok(())
}

#[test]
fn reconstructed_branch_ranks_must_match_before_output() -> Result<(), Failure> {
    let p = purchase()?;
    let mut flows = p.flows().to_vec();
    flows.swap(2, 3);
    let swapped = Process::new(p.id().cloned(), None, flows).with_nodes(p.nodes().to_vec());
    assert_eq!(write_bpmn(&swapped), Err(Failure::RoundTripMismatch));
    Ok(())
}

#[test]
fn document_order_alone_does_not_create_explicit_order() -> Result<(), Failure> {
    let text = xml(&purchase()?)?;
    let implicit = text.replace(
        "      <bpmn:outgoing>D</bpmn:outgoing>\n      <bpmn:outgoing>C</bpmn:outgoing>\n",
        "",
    );
    let implicit = implicit.replace(
        "default=\"D\">\n    </bpmn:exclusiveGateway>",
        "default=\"D\"/>",
    );
    let loaded = read_bpmn(implicit.as_bytes())?;
    assert!(matches!(
        loaded.flows()[2].origin(),
        FlowSource::Branch { outgoing: None, .. }
    ));
    assert_eq!(xml(&loaded)?, implicit);
    Ok(())
}

#[test]
fn lane_membership_must_agree_with_the_diagram_and_survive_reopen() -> Result<(), Failure> {
    let a = key("L1")?;
    let b = key("L2")?;
    let task = key("承認")?;
    let p = purchase()?
        .add_lane(a, "申請者 & 本人")
        .and_then(|p| p.add_lane(b, "承認者"))
        .and_then(|p| p.moved(&task, 355., 250.))
        .map_err(Failure::Edit)?;
    let text = xml(&p)?;
    let loaded = read_bpmn(text.as_bytes())?;
    assert_eq!(loaded, p);
    assert_eq!(
        loaded
            .lane_of(&loaded.nodes()[3])
            .map(flow_domain::Lane::name),
        Some("承認者")
    );
    assert!(text.contains("isHorizontal=\"true\""));
    check_bad_owners(&text)?;
    let foreign = text.replace("urn:neneflow:bpmn:1", "urn:external");
    assert_eq!(
        super::inspect(foreign.as_bytes())?,
        (p, crate::DocumentAccess::Import)
    );
    Ok(())
}

fn check_bad_owners(text: &str) -> Result<(), Failure> {
    let reference = "<bpmn:flowNodeRef>承認</bpmn:flowNodeRef>";
    assert!(text.contains(reference));
    for wrong in [
        String::new(),
        reference.repeat(2),
        reference.replace("承認", "存在しない"),
        reference.replace("承認", "申請"),
    ] {
        let changed = text.replace(reference, &wrong);
        assert!(read_bpmn(changed.as_bytes()).is_err());
        let (doc, access) = super::inspect(changed.as_bytes())?;
        assert!(matches!(access, crate::DocumentAccess::ReadOnly(_)));
        assert!(write_bpmn(&doc).is_err());
    }
    Ok(())
}
