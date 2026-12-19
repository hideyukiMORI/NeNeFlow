use super::{VALUE, XmlRejection, validate};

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
    let old = "fixtures/old.bpmn".as_ref();
    let new = "fixtures/new.bpmn".as_ref();
    let invalid = "Cargo.toml".as_ref();
    let pair = InputPair::open(old, new)?;
    assert_eq!(pair.validate_bpmn(), Ok(()));
    assert!(matches!(
        InputPair::open(old, invalid)?.validate_bpmn(),
        Err(PairFailure::New(_))
    ));
    assert!(matches!(
        InputPair::open(invalid, new)?.validate_bpmn(),
        Err(PairFailure::Old(_))
    ));
    assert_eq!(InputPair::open(old, new)?, pair);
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
