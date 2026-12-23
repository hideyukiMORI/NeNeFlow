use super::*;
use flow_domain::IntermediateEvent;

fn split(s: &EditSession, key: &str) -> Result<EditSession, EditRejection> {
    s.apply(Edit::LinkFlow {
        flow: &id(key)?,
        name: "再確認",
    })
}
#[test]
fn pair_keeps_branch_semantics_and_lane_membership() -> Result<(), EditRejection> {
    let first = purchase()?
        .apply(Edit::AddLane("担当"))?
        .apply(Edit::AddLane("確認"))?;
    for key in ["Flow_3", "Flow_4"] {
        let s = split(&first, key)?;
        assert_eq!(
            s.undo().as_ref().map(EditSession::process),
            Some(first.process())
        );
        let p = s.process();
        p.check_edit_rules()?;
        assert_eq!(p.flows().len(), 6);
        for edge in first.process().flows() {
            let new = p
                .flows()
                .iter()
                .find(|f| f.id() == edge.id())
                .ok_or(Reject::UnknownFlow)?;
            if edge.id().as_str() == key {
                assert_eq!(new.origin(), edge.origin());
                assert_eq!(new.condition(), edge.condition());
                assert_eq!(new.target(), &id("Link_1")?);
            } else {
                assert_eq!(new, edge);
            }
        }
        check_pair(&s, key)?;
    }
    Ok(())
}

fn check_pair(s: &EditSession, key: &str) -> Result<(), EditRejection> {
    let p = s.process();
    let a = &id("Link_1")?;
    let b = &id("Link_2")?;
    let send = p.link_peer(b).ok_or(Reject::UnknownNode)?;
    let receive = p.link_peer(a).ok_or(Reject::UnknownNode)?;
    assert_eq!(
        send.kind(),
        NodeKind::Intermediate(IntermediateEvent::LinkThrow)
    );
    assert_eq!(
        receive.kind(),
        NodeKind::Intermediate(IntermediateEvent::LinkCatch)
    );
    assert_eq!(p.lane_of(send), p.lanes().last());
    let target = if key == "Flow_3" { "Task_2" } else { "End_1" };
    let end = p
        .nodes()
        .iter()
        .find(|n| n.id().as_str() == target)
        .ok_or(Reject::UnknownNode)?;
    assert_eq!(p.lane_of(receive), p.lane_of(end));
    assert_eq!(
        p.lane_of(end),
        if key == "Flow_3" {
            p.lanes().first()
        } else {
            None
        }
    );
    check_join(s, a, b)
}

fn check_join(s: &EditSession, a: &ElementId, b: &ElementId) -> Result<(), EditRejection> {
    let p = s.process();
    assert!(s.apply(Edit::Remove(a)).is_err());
    assert!(s.apply(Edit::Remove(&id("Flow_6")?)).is_err());
    let joined = s.apply(Edit::JoinLink(b))?;
    assert_eq!(joined.process().flows().len(), 5);
    assert_eq!(joined.undo().as_ref().map(EditSession::process), Some(p));
    Ok(())
}

#[test]
fn pair_label_and_group_name_remain_independent() -> Result<(), EditRejection> {
    let s = split(&purchase()?, "Flow_3")?;
    let a = &id("Link_1")?;
    let b = &id("Link_2")?;
    let renamed = s
        .apply(Edit::Rename {
            id: a,
            name: Some("戻る"),
        })?
        .apply(Edit::RenameLink {
            id: b,
            name: "やり直し",
        })?;
    let p = renamed.process();
    let send = p.link_peer(b).ok_or(Reject::UnknownNode)?;
    assert_eq!(send.name(), Some("戻る"));
    assert_eq!(send.link_name(), Some("やり直し"));
    let receive = p.link_peer(a).ok_or(Reject::UnknownNode)?;
    assert_eq!(receive.name(), Some("再確認"));
    assert_eq!(receive.link_name(), send.link_name());
    let changed = renamed.apply(Edit::Move {
        id: a,
        x: 560.,
        y: 320.,
    })?;
    assert_eq!(changed.undo().as_ref().map(EditSession::process), Some(p));
    Ok(())
}

#[test]
fn pair_protects_scope_name_tail_and_history() -> Result<(), EditRejection> {
    let blank = embedded()?;
    let s = split(&blank, "Flow_2")?;
    let a = &id("Link_1")?;
    let peer = s.process().link_peer(a).ok_or(Reject::UnknownNode)?;
    assert_eq!(peer.parent(), Some(&id("SubProcess_1")?));
    assert!(
        s.apply(Edit::Move {
            id: a,
            x: 740.,
            y: 50.
        })
        .is_err()
    );
    assert!(s.apply(Edit::RenameLink { id: a, name: "  " }).is_err());
    let other = split(&s, "Flow_1")?;
    assert_eq!(other.process().link_peer(a), Some(peer));
    let tail = s.apply(Edit::Rename {
        id: &id("Flow_3")?,
        name: Some("注意"),
    })?;
    assert!(tail.apply(Edit::JoinLink(a)).is_err());
    assert_eq!(s.apply(Edit::JoinLink(a))?.process(), blank.process());
    Ok(())
}

#[test]
fn pair_rejects_duplicate_group_and_read_only() -> Result<(), EditRejection> {
    let before = purchase()?;
    let s = split(&before, "Flow_4")?;
    assert!(split(&s, "Flow_3").is_err());
    assert!(split(&s, "Flow_4").is_err());
    let back = s.undo().ok_or(Reject::InvalidTarget)?;
    assert_eq!(back.redo(), Some(s));
    let again = split(&back, "Flow_4")?;
    assert!(again.process().link_peer(&id("Link_3")?).is_some());
    assert!(split(&EditSession::inspect(before.process().clone()), "Flow_4").is_err());
    Ok(())
}

#[test]
fn several_throws_do_not_form_an_editable_pair() -> Result<(), EditRejection> {
    let s = split(&purchase()?, "Flow_4")?;
    let kind = NodeKind::Intermediate(IntermediateEvent::Throw);
    let mut third = flow_domain::FlowNode::placed(
        id("other")?,
        kind,
        Some("別経路"),
        kind.initial_bounds(760., 110.)
            .map_err(EditRejection::InvalidLayout)?,
    )?;
    assert!(third.define_link(None, "再確認"));
    let p = s
        .process()
        .with_added_node(third)
        .map_err(EditRejection::DuplicateId)?
        .with_connection(id("extra")?, &id("Task_2")?, &id("other")?)?;
    p.check_edit_rules()?;
    for key in ["Link_1", "Link_2", "other"] {
        let node = &id(key)?;
        assert!(p.link_peer(node).is_none());
        assert!(p.renamed_link(node, "片方").is_err());
        assert!(p.joined_link(node).is_err());
    }
    Ok(())
}

#[test]
fn send_avoids_the_other_branch_when_space_is_available() -> Result<(), EditRejection> {
    let s = split(&purchase()?, "Flow_3")?;
    let send = s
        .process()
        .link_peer(&id("Link_2")?)
        .ok_or(Reject::UnknownNode)?;
    let (_, y) = send.bounds().ok_or(Reject::MissingBounds)?.center();
    assert!((y - 270.).abs() > 18.);
    Ok(())
}
