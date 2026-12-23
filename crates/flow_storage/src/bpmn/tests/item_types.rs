use super::super::inspect;
use super::{Failure, Process, String, comparison_report, key, read_bpmn, sample_file, write_bpmn};
use crate::DocumentAccess;
use flow_review::ChangeKind;

fn example() -> Result<String, Failure> {
    sample_file("fixtures/item-types.bpmn")
}

fn imported(text: &str) -> Result<Process, Failure> {
    let (p, access) = inspect(text.as_bytes())?;
    assert_eq!(access, DocumentAccess::Import);
    Ok(p)
}

#[test]
fn forward_references_preserve_all_subjects_and_ids() -> Result<(), Failure> {
    let src = example()?;
    let p = imported(&src)?;
    let q = src
        .replace(
            "targetNamespace=",
            r#"xmlns:l="urn:example:data" targetNamespace="#,
        )
        .replace("itemSubjectRef=\"", "itemSubjectRef=\"l:")
        .replace("isCollection=\"true\"", "isCollection=\"1\"")
        .replace("isCollection=\"false\"", "isCollection=\"0\"");
    assert_eq!(imported(&q)?, p);
    for name in ["Batch", "Record", "Other"] {
        let id = key(name)?;
        assert_eq!(p.document_ids().filter(|k| **k == id).count(), 1);
        assert!(p.added_property(&key("Task_1")?, id, None).is_err());
    }
    let edited = p
        .renamed(&key("Task_1")?, Some("記帳"))
        .map_err(Failure::Edit)?;
    let bytes = write_bpmn(&edited)?;
    let xml = core::str::from_utf8(&bytes).map_err(|_| Failure::RoundTripMismatch)?;
    assert_eq!(xml.matches("itemSubjectRef=").count(), 7);
    assert!(xml.contains(r#"id="Other" itemKind="Information" isCollection="false""#));
    assert_eq!(read_bpmn(&bytes)?, edited);
    assert_eq!(comparison_report(&p, &edited)?.changes().count(), 1);
    Ok(())
}

#[test]
fn collection_edits_respect_type_and_default() -> Result<(), Failure> {
    use flow_domain::{ObjectField, ParameterChange};
    let p = imported(&example()?)?;
    assert!(
        p.changed_object(&key("formData")?, ObjectField::Collection(None))
            .is_err()
    );
    let task = key("Task_1")?;
    for (name, value) in [
        ("field", None),
        ("field", Some(false)),
        ("result", Some(true)),
    ] {
        assert!(
            p.changed_parameter(&task, &key(name)?, ParameterChange::Collection(value))
                .is_err()
        );
    }
    let same = p
        .changed_parameter(
            &task,
            &key("result")?,
            ParameterChange::Collection(Some(false)),
        )
        .map_err(Failure::Edit)?;
    assert_eq!(comparison_report(&p, &same)?.changes().count(), 0);
    assert_eq!(read_bpmn(&write_bpmn(&same)?)?, same);
    Ok(())
}

#[test]
fn review_declaration_defaults_and_subjects_separately() -> Result<(), Failure> {
    let src = example()?;
    let p = imported(&src)?;
    let same = imported(&src.replace(
        r#"id="Record"/>"#,
        r#"id="Record" itemKind="Information" isCollection="false"/>"#,
    ))?;
    assert_eq!(comparison_report(&p, &same)?.changes().count(), 0);
    let kind = imported(&src.replace("Physical", "Information"))?;
    let report = comparison_report(&p, &kind)?;
    assert_eq!(report.count(ChangeKind::Definition), 1);
    let s = alloc::format!("{}", report.without_layout());
    assert!(s.contains("項目型　物理　集合") && s.contains("項目型　情報　集合"));
    let changed = imported(&src.replace("itemSubjectRef=\"Record\"", "itemSubjectRef=\"Other\""))?;
    let report = comparison_report(&p, &changed)?;
    for k in [
        ChangeKind::Definition,
        ChangeKind::TaskIo,
        ChangeKind::Property,
        ChangeKind::Data,
    ] {
        assert_eq!(report.count(k), 1);
    }
    assert_eq!(report.changes().count(), 4);
    let text = alloc::format!("{}", report.without_layout());
    assert_eq!(text.matches("型 ID \"Other\"").count(), 4);
    Ok(())
}

#[test]
fn invalid_declarations_and_foreign_subjects_are_protected() -> Result<(), Failure> {
    let src = example()?;
    for invalid in [
        src.replace("Physical", "Object"),
        src.replace("itemKind=\"Physical\"", "structureRef=\"Task_1\""),
        src.replace("id=\"Record\"", "id=\"Record\" isCollection=\"true\""),
        src.replace(
            "itemSubjectRef=\"Batch\" isCollection=\"true\"",
            "itemSubjectRef=\"Batch\"",
        ),
        src.replace("itemSubjectRef=\"Record\"", "itemSubjectRef=\"Task_1\""),
        src.replace("itemSubjectRef=\"Record\"", "itemSubjectRef=\"unknown\""),
        src.replace("itemSubjectRef=\"Batch\"", "itemSubjectRef=\"x:Batch\"")
            .replace(
                "targetNamespace=",
                r#"xmlns:x="urn:outside" targetNamespace="#,
            ),
        src.replace("id=\"Record\"", "id=\"Record\" itemKind=\"\""),
    ] {
        assert_ne!(invalid, src);
        let (p, access) = inspect(invalid.as_bytes())?;
        assert!(matches!(access, DocumentAccess::ReadOnly(_)), "{invalid}");
        assert_eq!(write_bpmn(&p), Err(Failure::ReviewOnly));
    }
    assert!(inspect(src.replace("id=\"Other\"", "id=\"field\"").as_bytes()).is_err());
    Ok(())
}

#[test]
fn deleting_last_reference_keeps_typed_object_and_declaration() -> Result<(), Failure> {
    let src = sample_file("fixtures/data-shipping.bpmn")?
        .replace(
            "<bpmn:process ",
            r#"<bpmn:itemDefinition id="Document"/><bpmn:process "#,
        )
        .replace("受領書 &amp; 控え", "受領書")
        .replace(
            "<bpmn:dataObject ",
            r#"<bpmn:dataObject itemSubjectRef="Document" "#,
        );
    let p = imported(&src)?;
    let id = key("Ref_1")?;
    assert!(p.with_collection(&id, true).is_err());
    let next = p.removed(&id).map_err(Failure::Edit)?;
    let doc = next
        .data()
        .iter()
        .find(|item| item.id().as_str() == "Doc_1")
        .ok_or(Failure::RoundTripMismatch)?;
    assert_eq!(doc.subject(), Some(&key("Document")?));
    assert_eq!(read_bpmn(&write_bpmn(&next)?)?, next);
    Ok(())
}

#[test]
fn assignments_preserve_all_seven_slots_and_protect_used_types() -> Result<(), Failure> {
    let original = imported(&example()?)?;
    let mut p = original.clone();
    let slots: alloc::vec::Vec<_> = original
        .store_slots()
        .chain(original.page_slots())
        .collect();
    assert_eq!(slots.len(), 7);
    let item = key("Other")?;
    for slot in &slots {
        let before = p.clone();
        let old = slot.subject().ok_or(Failure::InvalidId)?;
        assert!(original.removed_item(old).is_err());
        p = p
            .assigned_item(None, slot.id(), None)
            .map_err(Failure::Edit)?;
        assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
        assert_eq!(comparison_report(&before, &p)?.changes().count(), 1);
        if slot.collection() == Some(true) {
            assert!(p.assigned_item(None, slot.id(), Some(&item)).is_err());
        }
        assert_eq!(
            p.assigned_item(None, slot.id(), Some(old))
                .map_err(Failure::Edit)?,
            before
        );
    }
    check_unused_types(&p)
}

fn check_unused_types(p: &Process) -> Result<(), Failure> {
    let empty = p
        .removed_item(&key("Batch")?)
        .map_err(Failure::Edit)?
        .removed_item(&key("Record")?)
        .map_err(Failure::Edit)?;
    assert_eq!(read_bpmn(&write_bpmn(&empty)?)?, empty);
    assert_eq!(empty.item_types().count(), 1);
    Ok(())
}

#[test]
fn item_only_import_requires_matching_empty_plane() -> Result<(), Failure> {
    let p = super::blank()?
        .created_item(key("Item")?, flow_domain::ItemKind::Information, false)
        .map_err(Failure::Edit)?;
    let native = write_bpmn(&p)?;
    let xml = core::str::from_utf8(&native).map_err(|_| Failure::InvalidText)?;
    let short = xml.replace(">\n    </bpmndi:BPMNPlane>", " />");
    assert_ne!(short, xml);
    assert_eq!(imported(&short)?, p);
    let (head, _) = short
        .split_once("<bpmndi:BPMNDiagram")
        .ok_or(Failure::InvalidText)?;
    for invalid in [
        alloc::format!("{head}</bpmn:definitions>"),
        short.replace(r#"bpmnElement="Process_1""#, r#"bpmnElement="Item""#),
        short.replace(r#"id="Item""#, r#"id="Item" structureRef="other""#),
    ] {
        assert_ne!(invalid, short);
        assert!(inspect(invalid.as_bytes()).is_err());
    }
    Ok(())
}
