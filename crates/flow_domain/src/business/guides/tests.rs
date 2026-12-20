use crate::{
    Business, BusinessId, ElementId, FlowNode, Guide, GuideChange as Change, NodeKind, Process,
};
use alloc::{vec, vec::Vec};

fn task(id: &str, name: &str) -> Result<FlowNode, &'static str> {
    Ok(FlowNode::new(
        ElementId::parse(id).map_err(|_| "id")?,
        NodeKind::Task,
        Some(name.into()),
    ))
}
fn sample() -> Result<Business, &'static str> {
    let nodes = vec![task("A", "承認")?, task("B", "承認")?];
    let p = Process::new(None, None, Vec::new()).with_nodes(nodes);
    let id = BusinessId::new(1).ok_or("id")?;
    let b = Business::first(id, "購買", p).ok_or("first")?;
    let base = b.revision();
    let a = b.current().nodes()[0].id().clone();
    let other = b.current().nodes()[1].id().clone();
    b.change_guide(base, Change::Owner(&a, "甲"))
        .and_then(|b| b.change_guide(base, Change::Owner(&other, "乙")))
        .ok_or("owner")
}

#[test]
fn guide_never_infers_from_duplicate_names_deleted_or_reused_ids() -> Result<(), &'static str> {
    let b = sample()?;
    let rev = b.revision();
    let a = (rev, b.current().nodes()[0].id().clone());
    let old = (rev, b.current().nodes()[1].id().clone());
    let p = Process::new(None, None, Vec::new())
        .with_nodes(vec![task("A", "再利用")?, task("C", "承認")?]);
    let b = b
        .with_draft(p)
        .and_then(|b| b.published("再採番"))
        .ok_or("publish")?;
    let current = b.revision();
    let new = b.current().nodes()[1].id().clone();
    assert_eq!(b.pending().len(), 2);
    assert!(b.guide(&(current, a.1.clone())).is_none());
    assert!(b.guide(&(current, new.clone())).is_none());
    assert!(b.clone().change_guide(rev, Change::Dismiss(&a)).is_none());
    assert!(
        b.clone()
            .change_guide(current, Change::Transfer(&old, &old.1))
            .is_none()
    );
    let b = b
        .change_guide(current, Change::Transfer(&old, &new))
        .ok_or("transfer")?;
    assert!(
        b.clone()
            .change_guide(current, Change::Transfer(&a, &new))
            .is_none()
    );
    let b = b
        .change_guide(current, Change::Dismiss(&a))
        .ok_or("dismiss")?;
    assert!(b.pending().is_empty());
    assert_eq!(b.guide(&(current, new)).map(Guide::owner), Some("乙"));
    assert_eq!(b.guide(&a).map(Guide::owner), Some("甲"));
    Ok(())
}
