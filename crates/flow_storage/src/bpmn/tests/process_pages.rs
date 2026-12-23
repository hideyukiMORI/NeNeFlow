use super::{Failure, NodeKind, Process, comparison_report, read_bpmn, sample_file, write_bpmn};
use crate::{DocumentAccess, bpmn::inspect};
use flow_domain::CallKind;

fn sample() -> Result<alloc::string::String, Failure> {
    sample_file("fixtures/process-pages.bpmn")
}

fn imported(xml: &str) -> Result<Process, Failure> {
    let (p, access) = inspect(xml.as_bytes())?;
    assert_eq!(access, DocumentAccess::Import);
    assert_eq!(read_bpmn(&write_bpmn(&p)?)?, p);
    Ok(p)
}

#[test]
fn process_pages_resolve_forward_and_shared_targets() -> Result<(), Failure> {
    let xml = sample()?;
    for source in [xml.clone(), xml.replace(" isExpanded=\"false\"", "")] {
        let p = imported(&source)?;
        assert_eq!(p.diagrams().count(), 2);
        assert_eq!(p.nodes().len(), 1);
        assert_eq!(
            p.nodes()[0].kind(),
            NodeKind::CallActivity(CallKind::Process)
        );
        assert!(p.nodes()[0].collapsed());
        check_detail(&p)?;
    }
    Ok(())
}
fn check_detail(p: &Process) -> Result<(), Failure> {
    let page = p.diagrams().nth(1).ok_or(Failure::InvalidId)?;
    assert_eq!(page.id(), p.nodes()[0].called_element());
    assert_eq!(
        page.nodes()[0].kind(),
        NodeKind::CallActivity(CallKind::UserTask)
    );
    assert_eq!(
        page.nodes()[1].kind(),
        NodeKind::CallActivity(CallKind::Task)
    );
    assert_eq!(page.flows()[0].source(), page.nodes()[0].id());
    assert!(page.flows()[0].layout().is_some());
    assert!(p.document_ids().any(|id| id.as_str() == "Record"));
    Ok(())
}

#[test]
fn process_pages_resolve_backward_calls() -> Result<(), Failure> {
    let source = sample()?
        .replace("calledElement=\"Detail\"", "calledElement=\"Inspect\"")
        .replace("calledElement=\"Archive\"", "calledElement=\"Main\"")
        .replace(" isExpanded=\"false\"", "");
    let p = imported(&source)?;
    let page = p.diagrams().nth(1).ok_or(Failure::InvalidId)?;
    assert_eq!(p.id(), page.nodes()[1].called_element());
    Ok(())
}

#[test]
fn process_pages_protect_invalid_ownership_and_incomplete_diagrams() -> Result<(), Failure> {
    let xml = sample()?;
    for (a, b) in [
        ("calledElement=\"Detail\"", "calledElement=\"Main\""),
        ("calledElement=\"Detail\"", "calledElement=\"Check\""),
        ("calledElement=\"Archive\"", "calledElement=\"Missing\""),
        ("sourceRef=\"Check\"", "sourceRef=\"Run\""),
        ("bpmnElement=\"Detail\"", "bpmnElement=\"Main\""),
        ("bpmnElement=\"Check\"", "bpmnElement=\"Run\""),
        ("id=\"Check\"", "id=\"Run\""),
        ("id=\"CheckShape\"", "id=\"RunShape\""),
        ("isExpanded=\"false\"", "isExpanded=\"true\""),
        (
            "<bpmn:callActivity id=\"Check\"",
            "<bpmn:task id=\"Extra\"/><bpmn:callActivity id=\"Check\"",
        ),
        (
            "<bpmn:process id=\"Detail\"",
            "<bpmn:process id=\"Extra\"/><bpmn:process id=\"Detail\"",
        ),
    ] {
        let result = inspect(xml.replace(a, b).as_bytes());
        if let Ok((p, access)) = result {
            assert!(
                matches!(access, DocumentAccess::ReadOnly(_)),
                "{b} {access:?}"
            );
            assert!(write_bpmn(&p).is_err());
        }
    }
    Ok(())
}
#[test]
fn process_pages_compare_second_diagram_and_guard_moved_ids() -> Result<(), Failure> {
    let xml = sample()?;
    let original = imported(&xml)?;
    let edited = imported(&xml.replace("機材を点検", "機材を再確認"))?;
    let report = comparison_report(&original, &edited)?;
    let summary = alloc::format!("{report}");
    assert_eq!(report.changes().count(), 1);
    assert!(summary.contains("機材を再確認"));
    assert!(summary.contains("プロセス図 2件"));
    let moved = imported(
        &xml.replace("Run", "Temp")
            .replace("Check", "Run")
            .replace("Temp", "Check"),
    )?;
    assert!(comparison_report(&original, &moved).is_err());
    Ok(())
}
#[test]
fn process_pages_prevent_mixed_pool_and_propagate_read_only() -> Result<(), Failure> {
    let xml = sample()?;
    let p = imported(&xml)?;
    let pool = flow_domain::FlowNode::placed(
        super::key("Other")?,
        NodeKind::Pool,
        Some("他部門"),
        NodeKind::Pool
            .initial_bounds(100., 500.)
            .map_err(|_| Failure::InvalidText)?,
    )
    .map_err(Failure::Edit)?;
    assert!(p.scoped_node(pool).is_err());
    let (protected, access) = inspect(
        xml.replace("機材を点検", "機材を点検\" custom=\"value")
            .as_bytes(),
    )?;
    assert!(matches!(access, DocumentAccess::ReadOnly(_)));
    assert!(protected.diagrams().all(Process::is_review_only));
    assert!(write_bpmn(&protected).is_err());
    Ok(())
}
