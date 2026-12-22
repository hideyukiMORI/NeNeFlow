use super::{VALUE, XmlRejection};
use flow_review::ReviewSession;
fn parse(bytes: &[u8]) -> Result<flow_domain::Process, crate::XmlFailure> {
    super::parse(&|| false, bytes)
}
use std::fs::File;
use std::io::Read;
fn validate(bytes: &[u8]) -> Result<(), crate::XmlFailure> {
    parse(bytes).map(drop)
}

const ROOT: &str = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL">"#;
const END: &str = "</definitions>";

#[test]
fn prefixes_do_not_define_identity() {
    assert_eq!(
        validate([ROOT, "<process/>", END].concat().as_bytes()),
        Ok(())
    );
    assert_eq!(
        validate(br#"<b:definitions xmlns:b="http://www.omg.org/spec/BPMN/20100524/MODEL"><b:process/></b:definitions>"#),
        Ok(())
    );
    let wrong = validate(br#"<b:definitions xmlns:b="urn:other"/>"#);
    assert_eq!(
        wrong.as_ref().map_err(|e| e.reason()),
        Err(&XmlRejection::WrongRoot)
    );
}

#[test]
fn doctype_is_rejected_before_content() {
    let doc = [
        r#"<!DOCTYPE definitions SYSTEM "file:///unavailable">"#,
        ROOT,
        END,
    ]
    .concat();
    let result = validate(doc.as_bytes());
    assert_eq!(
        result.as_ref().map_err(|e| e.reason()),
        Err(&XmlRejection::Doctype)
    );
    assert!(
        validate(
            [
                r#"<!DOCTYPE definitions [<!ENTITY e "value">]>"#,
                ROOT,
                "&e;",
                END
            ]
            .concat()
            .as_bytes()
        )
        .is_err()
    );
}

#[test]
fn malformed_documents_have_positions() {
    let broken = validate([ROOT, "\n<process></wrong>", END].concat().as_bytes());
    assert!(broken.is_err_and(|e| e.line() == 2 && e.column() > 0));
    assert!(validate([ROOT, END, ROOT, END].concat().as_bytes()).is_err());
    assert!(validate(b"").is_err());
    assert!(
        validate(
            [
                ROOT,
                r#"<x xmlns:a="urn:q" xmlns:b="urn:q" a:x="1" b:x="2"/>"#,
                END
            ]
            .concat()
            .as_bytes()
        )
        .is_err()
    );
}

#[test]
fn bounded_structure() {
    for count in [127, 128] {
        let doc = [
            ROOT,
            "<process/>",
            &"<x>".repeat(count),
            &"</x>".repeat(count),
            END,
        ]
        .concat();
        assert_eq!(validate(doc.as_bytes()).is_ok(), count == 127);
    }
    for count in [99_998, 99_999] {
        let doc = [ROOT, "<process/>", &"<x/>".repeat(count), END].concat();
        assert_eq!(validate(doc.as_bytes()).is_ok(), count == 99_998);
    }
}

#[test]
fn splitting_text_does_not_bypass_limit() {
    let text = "x".repeat(VALUE);
    assert!(validate([ROOT, "<process/>", &text, END].concat().as_bytes()).is_ok());
    assert!(
        validate(
            [ROOT, "<process/>", &text, "<![CDATA[y]]>", END]
                .concat()
                .as_bytes()
        )
        .is_err()
    );
}

#[test]
fn pair_validation_identifies_the_failed_side() -> Result<(), crate::OpenFailure> {
    use crate::{InputPair, PairFailure};
    let mut session = ReviewSession::<(), ()>::empty();
    let request = session.begin();
    let old = "fixtures/old.bpmn".as_ref();
    let new = "fixtures/new.bpmn".as_ref();
    let invalid = "Cargo.toml".as_ref();
    let pair = InputPair::open(&request, old, new)?;
    let parsed = pair.parse_bpmn(&request);
    assert!(parsed.is_ok_and(|p| p.old_process() == p.new_process()));
    assert!(matches!(
        InputPair::open(&request, old, invalid)?.parse_bpmn(&request),
        Err(PairFailure::New(_))
    ));
    assert!(matches!(
        InputPair::open(&request, invalid, new)?.parse_bpmn(&request),
        Err(PairFailure::Old(_))
    ));
    assert_eq!(InputPair::open(&request, old, new)?, pair);
    Ok(())
}

#[test]
fn forward_references_and_cycles() {
    let body = r#"<process>
        <sequenceFlow id="a" sourceRef="one" targetRef="two"/>
        <sequenceFlow id="b" sourceRef="two" targetRef="one"/>
        <task id="one"/><exclusiveGateway id="two"/>
        <ext:task xmlns:ext="urn:other" id="one"/>
    </process>"#;
    assert_eq!(validate([ROOT, body, END].concat().as_bytes()), Ok(()));
}

#[test]
fn invalid_ids_and_process_scope() {
    for (body, reason) in [
        ("", XmlRejection::ProcessCount),
        ("<process/><process/>", XmlRejection::ProcessCount),
        (r#"<process/><task id="x"/>"#, XmlRejection::OutsideProcess),
        (
            r#"<process><task id=""/></process>"#,
            XmlRejection::InvalidId,
        ),
        (
            r#"<process id="p"><task id="p"/></process>"#,
            XmlRejection::DuplicateId,
        ),
    ] {
        let result = validate([ROOT, body, END].concat().as_bytes());
        assert_eq!(result.as_ref().map_err(|e| e.reason()), Err(&reason));
    }
}

#[test]
fn report_the_original_flow_location() {
    let nodes =
        r#"<process><startEvent id="s"/><endEvent id="e"/><x:task xmlns:x="urn:other" id="x"/>"#;
    for (attrs, reason) in [
        (r#"targetRef="e""#, XmlRejection::MissingSource),
        (r#"sourceRef="s""#, XmlRejection::MissingTarget),
        (
            r#"sourceRef="e" targetRef="e""#,
            XmlRejection::InvalidSource,
        ),
        (
            r#"sourceRef="s" targetRef="s""#,
            XmlRejection::InvalidTarget,
        ),
        (
            r#"sourceRef="s" targetRef="x""#,
            XmlRejection::InvalidTarget,
        ),
        (
            r#"sourceRef="s" targetRef="missing""#,
            XmlRejection::InvalidTarget,
        ),
    ] {
        let doc = [
            ROOT,
            nodes,
            "\n<sequenceFlow id=\"f\" ",
            attrs,
            "/>\n</process>",
            END,
        ]
        .concat();
        let result = validate(doc.as_bytes());
        assert_eq!(result.as_ref().map_err(|e| e.reason()), Err(&reason));
        assert!(result.is_err_and(|e| e.line() == 2 && e.column() == 1));
    }
}

fn expression_doc(content: &str) -> Result<flow_domain::Process, crate::XmlFailure> {
    let doc = [
        r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" expressionLanguage="urn:default">"#,
        r#"<process id="order"><task id="a"/><task id="b"/><sequenceFlow id="f" sourceRef="a" targetRef="b">"#,
        content, "</sequenceFlow></process>", END
    ].concat();
    parse(doc.as_bytes())
}

#[test]
fn preserve_condition_and_language() -> Result<(), crate::XmlFailure> {
    use flow_domain::{Condition, ElementId, SequenceFlow};
    let process = expression_doc(
        r#"<conditionExpression language="urn:rule"> 金額 &gt;<![CDATA[= 50]]><!--note-->万 </conditionExpression>"#,
    )?;
    assert_eq!(process.id().map(ElementId::as_str), Some("order"));
    assert_eq!(process.expression_language(), Some("urn:default"));
    let flow = process.flows().first();
    assert_eq!(
        flow.map(SequenceFlow::condition),
        Some(Condition::Expression(" 金額 >= 50万 "))
    );
    assert_eq!(flow.and_then(SequenceFlow::language), Some("urn:rule"));
    assert_eq!(flow.map(|f| f.source().as_str()), Some("a"));
    assert_eq!(flow.map(|f| f.target().as_str()), Some("b"));
    assert_eq!(flow.map(|f| f.id().as_str()), Some("f"));
    for (body, expected) in [
        ("", Condition::Absent),
        ("<conditionExpression/>", Condition::Expression("")),
        (
            "<conditionExpression>  </conditionExpression>",
            Condition::Expression("  "),
        ),
    ] {
        assert_eq!(
            expression_doc(body)?
                .flows()
                .first()
                .map(SequenceFlow::condition),
            Some(expected)
        );
    }
    Ok(())
}

#[test]
fn ambiguous_condition_is_rejected() {
    for (body, expected) in [
        (
            "<conditionExpression/><conditionExpression/>",
            XmlRejection::DuplicateCondition,
        ),
        (
            "<conditionExpression><x/></conditionExpression>",
            XmlRejection::NestedCondition,
        ),
        (
            "<x><conditionExpression/></x>",
            XmlRejection::MisplacedCondition,
        ),
    ] {
        assert_eq!(
            expression_doc(body).as_ref().map_err(|e| e.reason()),
            Err(&expected)
        );
    }
}

fn gateway_doc(default: &str, outgoing: &str) -> Result<flow_domain::Process, crate::XmlFailure> {
    let doc = [
        ROOT,
        r#"<process><sequenceFlow id="a" sourceRef="g" targetRef="x"/>
        <exclusiveGateway id="g" default=""#,
        default,
        r#"">"#,
        outgoing,
        r#"</exclusiveGateway><task id="x"/>
        <sequenceFlow id="b" sourceRef="g" targetRef="x"/>
        <sequenceFlow id="c" sourceRef="x" targetRef="g"/></process>"#,
        END,
    ]
    .concat();
    parse(doc.as_bytes())
}

#[test]
fn gateway_roles_and_order() -> Result<(), crate::XmlFailure> {
    use flow_domain::{BranchRole, FlowSource};
    let process = gateway_doc("a", "<outgoing>b</outgoing><outgoing> a </outgoing>")?;
    assert!(
        matches!(process.flows().first().map(flow_domain::SequenceFlow::origin),
        Some(FlowSource::Exclusive {role:BranchRole::Default,document,outgoing:Some(rank),..})
        if document.get() == 1 && rank.get() == 2)
    );
    let implicit = gateway_doc("b", "")?;
    assert!(matches!(
        implicit
            .flows()
            .first()
            .map(flow_domain::SequenceFlow::origin),
        Some(FlowSource::Exclusive {
            role: BranchRole::Regular,
            outgoing: None,
            ..
        })
    ));
    Ok(())
}

#[test]
fn invalid_gateway_references() {
    for (default, outgoing, reason) in [
        ("c", "", XmlRejection::InvalidDefault),
        ("missing", "", XmlRejection::InvalidDefault),
        ("a", "<outgoing>a</outgoing>", XmlRejection::InvalidOutgoing),
        (
            "a",
            "<outgoing>a</outgoing><outgoing>a</outgoing>",
            XmlRejection::InvalidOutgoing,
        ),
        (
            "a",
            "<outgoing>a</outgoing><outgoing>c</outgoing>",
            XmlRejection::InvalidOutgoing,
        ),
        (
            "a",
            "<outgoing><x/></outgoing>",
            XmlRejection::InvalidOutgoing,
        ),
    ] {
        assert_eq!(
            gateway_doc(default, outgoing)
                .as_ref()
                .map_err(|e| e.reason()),
            Err(&reason)
        );
    }
}

#[test]
fn purchase_files_keep_both_changes() -> Result<(), crate::OpenFailure> {
    use flow_domain::{ChangeSet, Condition};
    use flow_review::{FlowReview, Origin, review_flows};
    let mut session = ReviewSession::<(), ()>::empty();
    let request = session.begin();
    let pair = crate::InputPair::open(
        &request,
        "fixtures/purchase-old.bpmn".as_ref(),
        "fixtures/purchase-new.bpmn".as_ref(),
    )?;
    let parsed = pair.parse_bpmn(&request);
    assert!(parsed.is_ok_and(|docs| {
        let rows = review_flows(&request,
            docs.old_process(),
            docs.new_process(),
            Origin::ConfirmedSame,
        );
        assert!(rows.as_ref().is_ok_and(|report| {
            use alloc::string::ToString;
            use flow_review::ChangeKind;
            let text = report.to_string();

            let mut expected = alloc::string::String::new();
            assert!(
                File::open("fixtures/purchase-report.txt")
                    .and_then(|mut file| file.read_to_string(&mut expected))
                    .is_ok()
            );
            assert_eq!(text, expected);
            assert!(text.contains("一覧 2件（うち条件 1件、配置 1件、対応確認待ち 0件）"));
            assert!(text.contains("旧版　ID \"route\"　\"amount >= 1000000\""));
            assert!(text.contains("新版　ID \"route\"　\"amount >= 500000\""));
            assert!(text.contains("(10, 20) → (45, 20) → (50, 80)"));
            report.count(ChangeKind::Condition) == 1
                && report.count(ChangeKind::Layout) == 1
                && report
                    .changes()
                    .map(|item| item.kind())
                    .eq([ChangeKind::Condition, ChangeKind::Layout])
                && report
                    .changes()
                    .filter(|item| item.kind() != ChangeKind::Layout)
                    .count()
                    == 1
        }));
        matches!(rows.as_ref().map(|report| report.rows()),Ok([FlowReview::Matched(row), FlowReview::Node(_), FlowReview::Node(_)])
            if row.changes() == ChangeSet::ConditionAndLayout && row.condition_changed()
            && row.old_flow().condition() == Condition::Expression("amount >= 1000000")
            && row.new_flow().condition() == Condition::Expression("amount >= 500000")
            && row.new_flow().layout().is_some_and(|edge| edge.points().len() == 3))
    }));
    Ok(())
}

fn diagram(edge: &str) -> Result<flow_domain::Process, crate::XmlFailure> {
    diagram_to(edge, "b")
}

fn diagram_to(edge: &str, target: &str) -> Result<flow_domain::Process, crate::XmlFailure> {
    let input = alloc::format!(
        r#"{ROOT}<process id="p"><task id="a"/><task id="b"/><sequenceFlow id="f" sourceRef="a" targetRef="{target}"/></process>
        <d:BPMNDiagram xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:i="http://www.omg.org/spec/DD/20100524/DI">
        <d:BPMNPlane bpmnElement="p">{edge}</d:BPMNPlane></d:BPMNDiagram>{END}"#
    );
    parse(input.as_bytes())
}

#[test]
fn route_summary_respects_point_count_and_target() -> Result<(), crate::XmlFailure> {
    use alloc::string::ToString;
    use flow_review::{Origin, review_flows};
    let edge = r#"<d:BPMNEdge bpmnElement="f"><i:waypoint x="1" y="2"/><i:waypoint x="1" y="3"/><i:waypoint x="1" y="2"/></d:BPMNEdge>"#;
    let old = diagram(edge)?;
    let moved = diagram_to(
        &edge
            .replace("x=\"1\"", "x=\"4\"")
            .replace("y=\"2\"", "y=\"5\""),
        "a",
    )?;
    let shorter = diagram(&edge.replace(r#"<i:waypoint x="1" y="3"/>"#, ""))?;
    let mut session = ReviewSession::<(), ()>::empty();
    let request = session.begin();
    assert!(review_flows(&request, &old, &moved, Origin::ConfirmedSame).is_ok_and(|report| {
        let text = report.to_string();
        text.contains("経路の配置　1〜3点目の X　1 → 4　1点目の Y　2 → 5　3点目の Y　2 → 5　接続先 ID が変更")
            && !text.contains("接続先 ID は同じ")
            && report.without_layout().to_string().contains("1. 接続先")
    }));
    assert!(
        review_flows(&request, &old, &shorter, Origin::ConfirmedSame).is_ok_and(|report| {
            let text = report.to_string();
            text.contains("経路の配置　3点 → 2点　接続先 ID は同じ") && !text.contains("点目")
        })
    );
    Ok(())
}

#[test]
fn missing_and_invalid_diagrams() -> Result<(), crate::XmlFailure> {
    use alloc::string::ToString;
    use flow_domain::ChangeSet;
    use flow_review::{FlowReview, Origin, review_flows};
    let edge = r#"<d:BPMNEdge bpmnElement="f"><i:waypoint x="-0" y="2.5"/><i:waypoint x="1" y="3"/></d:BPMNEdge>"#;
    let old = diagram("")?;
    let new = diagram(edge)?;
    let rows = review_flows(
        &ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(
        matches!(rows.as_ref().map(|report| report.rows()),Ok([FlowReview::Matched(row), FlowReview::Node(_), FlowReview::Node(_)]) if row.changes() == ChangeSet::LayoutOnly && row.old_flow().layout().is_none())
    );
    assert_eq!(new, diagram(&edge.replace("-0", "0.0"))?);
    assert!(rows.is_ok_and(|report| {
        report
            .to_string()
            .contains("経路の配置　図形なし → 2点　接続先 ID は同じ")
    }));
    assert!(
        review_flows(
            &ReviewSession::<(), ()>::empty().begin(),
            &new,
            &old,
            Origin::ConfirmedSame,
        )
        .is_ok_and(|report| report.to_string().contains("経路の配置　2点 → 図形なし"))
    );
    for invalid in [
        edge.repeat(2),
        edge.replace("-0", "NaN"),
        edge.replace("-0", "1e900"),
        edge.replace("\"f\"", "\"missing\""),
        edge.replace("i:waypoint", "d:waypoint"),
    ] {
        assert!(diagram(&invalid).is_err());
    }
    Ok(())
}

#[test]
fn unknown_content_survives_an_empty_flow_list() -> Result<(), crate::XmlFailure> {
    use flow_review::{Origin, review_flows};
    let old = parse([ROOT, r#"<process id="p"/>"#, END].concat().as_bytes())?;
    let new = parse([ROOT, r#"<process id="p"><extensionElements><x:data xmlns:x="urn:other"/></extensionElements><laneSet/></process>
    <d:BPMNDiagram xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI"><d:BPMNPlane><d:BPMNLabel/></d:BPMNPlane></d:BPMNDiagram>"#, END].concat().as_bytes())?;
    let result = review_flows(
        &ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(result.is_ok_and(|report| report.rows().is_empty()
        && report.old_limits().extensions() == 0
        && report.new_limits().extensions() == 1
        && report.new_limits().unsupported_model() == 1
        && report.new_limits().unsupported_diagram() == 1));
    Ok(())
}

#[test]
fn typed_tasks_with_same_id_remain_distinct_in_review() -> Result<(), crate::XmlFailure> {
    use alloc::string::ToString;
    use flow_review::{Origin, review_flows};
    let task = |tag: &str| {
        parse(
            [
                ROOT,
                "<process id=\"p\"><",
                tag,
                " id=\"t\" name=\"確認\"/></process>",
                END,
            ]
            .concat()
            .as_bytes(),
        )
    };
    for (left, right) in [
        ("userTask", "serviceTask"),
        ("task", "userTask"),
        ("task", "serviceTask"),
        ("task", "manualTask"),
        ("userTask", "manualTask"),
        ("serviceTask", "manualTask"),
    ] {
        let old = task(left)?;
        let new = task(right)?;
        let report = review_flows(
            &ReviewSession::<(), ()>::empty().begin(),
            &old,
            &new,
            Origin::ConfirmedSame,
        );
        assert!(report.is_ok_and(|r| {
            let text = r.to_string();
            r.pending_count() == 1
                && text.contains("種別が異なるため")
                && text.contains(if right == "userTask" {
                    "ユーザータスク"
                } else if right == "manualTask" {
                    "手作業タスク"
                } else {
                    "サービスタスク"
                })
        }));
    }
    Ok(())
}

#[test]
fn parallel_is_distinct_from_exclusive_in_review() -> Result<(), crate::XmlFailure> {
    use alloc::string::ToString;
    use flow_review::{Origin, review_flows};
    let old = parse(
        [
            ROOT,
            r#"<process id="p"><exclusiveGateway id="g" name="判断"/></process>"#,
            END,
        ]
        .concat()
        .as_bytes(),
    )?;
    let new = parse(
        [
            ROOT,
            r#"<process id="p"><parallelGateway id="g" name="並行"/></process>"#,
            END,
        ]
        .concat()
        .as_bytes(),
    )?;
    let report = review_flows(
        &ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(report.is_ok_and(|r| {
        let text = r.to_string();
        r.pending_count() == 1
            && text.contains("種別が異なるため")
            && text.contains("並列分岐・合流")
            && text.contains("排他分岐")
    }));
    Ok(())
}

#[test]
fn node_names_require_matching_identity_and_type() -> Result<(), crate::XmlFailure> {
    use alloc::string::ToString;
    use flow_review::{ChangeKind, Origin, review_flows};
    let before = r#"<process id="p"><task id="a" name="承認"/><task id="b"/><task id="c" name="承認"/><task id="d"/></process>"#;
    let after = r#"<process id="p"><task id="a" name="部長承認"/><exclusiveGateway id="b"/><task id="e" name="承認"/><task id="d" name=""/></process>"#;
    let old = parse([ROOT, before, END].concat().as_bytes())?;
    let new = parse([ROOT, after, END].concat().as_bytes())?;
    let report = review_flows(
        &ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(report.is_ok_and(|r| {
        let text = r.to_string();
        r.pending_count() == 3
            && r.count(ChangeKind::Name) == 2
            && text.contains("新版　タスク ID \"a\"　\"部長承認\"")
            && text.contains("旧版　タスク ID \"d\"　名称なし")
            && text.contains("新版　タスク ID \"d\"　\"\"")
            && text.contains("種別が異なるため")
    }));
    assert!(
        review_flows(
            &ReviewSession::<(), ()>::empty().begin(),
            &new,
            &old,
            Origin::ConfirmedSame
        )
        .is_ok_and(|r| r.pending_count() == 3
            && r.to_string()
                .contains("旧版　タスク ID \"a\"　\"部長承認\""))
    );
    Ok(())
}

const SHAPE: &str = r#"<d:BPMNShape bpmnElement="a" xmlns:c="http://www.omg.org/spec/DD/20100524/DC">
 <c:Bounds x="-15" y="12" width="60" height="40"/>
 <d:BPMNLabel><c:Bounds x="1" y="2" width="3" height="4"/></d:BPMNLabel>
</d:BPMNShape>"#;

#[test]
fn node_bounds_and_name_are_independent() -> Result<(), crate::XmlFailure> {
    use alloc::string::ToString;
    use flow_review::{ChangeKind, Origin, review_flows};
    let old = diagram(SHAPE)?;
    let new = parse([ROOT,r#"<process id="p"><task id="a" name="受付"/><task id="b"/><sequenceFlow id="f" sourceRef="a" targetRef="b"/></process>
        <d:BPMNDiagram xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI"><d:BPMNPlane bpmnElement="p">"#,
        &SHAPE.replace("60","70"),"</d:BPMNPlane></d:BPMNDiagram>",END].concat().as_bytes())?;
    let report = review_flows(
        &ReviewSession::<(), ()>::empty().begin(),
        &old,
        &new,
        Origin::ConfirmedSame,
    );
    assert!(report.is_ok_and(|r| {
        let text = r.to_string();
        r.count(ChangeKind::Name) == 1
            && r.count(ChangeKind::Layout) == 1
            && text.contains("ノードの配置")
            && text.contains("位置 (-15, 12)　幅 60　高さ 40")
            && text.contains("幅 70")
    }));
    let none = diagram("")?;
    assert!(
        review_flows(
            &ReviewSession::<(), ()>::empty().begin(),
            &old,
            &none,
            Origin::ConfirmedSame
        )
        .is_ok_and(|r| r.to_string().contains("図形なし"))
    );
    Ok(())
}

#[test]
fn invalid_node_bounds() {
    for invalid in [
        SHAPE.repeat(2),
        SHAPE.replace("60", "0"),
        SHAPE.replace("60", "-5"),
        SHAPE.replace("-15", "NaN"),
        SHAPE.replace("\"a\"", "\"missing\""),
        SHAPE.replace("c:Bounds", "d:Bounds"),
        SHAPE.replace("height=\"40\"", ""),
    ] {
        assert!(diagram(&invalid).is_err());
    }
}

#[test]
fn cancelled_pair_cannot_reach_review() -> Result<(), crate::OpenFailure> {
    use crate::{InputPair, OpenFailure, PairFailure, ReadFailure};
    let mut session = ReviewSession::<(), ()>::empty();
    let request = session.begin();
    let old = "fixtures/old.bpmn".as_ref();
    let new = "fixtures/new.bpmn".as_ref();
    let pair = InputPair::open(&request, old, new)?;
    session.cancel();
    assert_eq!(
        InputPair::open(&request, old, new),
        Err(OpenFailure::Old(ReadFailure::Cancelled))
    );
    assert!(
        matches!(pair.parse_bpmn(&request), Err(PairFailure::Old(error)) if error.reason() == &XmlRejection::Cancelled)
    );
    Ok(())
}

#[test]
fn flow_names_are_independent_of_conditions_and_layout() -> Result<(), crate::XmlFailure> {
    use alloc::string::ToString;
    use flow_review::{ChangeKind, Origin, review_flows};
    let model = |name: &str, expr: &str| {
        parse([ROOT,r#"<process id="p"><task id="a"/><task id="b"/><sequenceFlow id="f" sourceRef="a" targetRef="b" "#,name,"><conditionExpression>",expr,"</conditionExpression></sequenceFlow></process>",END].concat().as_bytes())
    };
    let old = model(r#"name="承認""#, "A")?;
    let new = model(r#"name="差戻し""#, "B")?;
    let absent = model("", "B")?;
    let empty = model(r#"name="""#, "B")?;
    let mut session = ReviewSession::<(), ()>::empty();
    let request = session.begin();
    assert!(
        review_flows(&request, &old, &new, Origin::ConfirmedSame).is_ok_and(|report| {
            let text = report.without_layout().to_string();
            report.count(ChangeKind::Condition) == 1
                && report.count(ChangeKind::Name) == 1
                && text.contains("経路の名称")
                && text.contains("承認")
                && text.contains("差戻し")
        })
    );
    assert!(
        review_flows(&request, &absent, &empty, Origin::ConfirmedSame).is_ok_and(|report| {
            let text = report.to_string();
            report.changes().count() == 1 && text.contains("名称なし") && text.contains("\"\"")
        })
    );
    Ok(())
}
