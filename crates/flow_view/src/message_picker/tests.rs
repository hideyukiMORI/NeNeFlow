use super::*;
use crate::{Sheet, controls::Controls};
use alloc::boxed::Box;
use flow_domain::{DiagramRejection as Reject, FlowNode, IntermediateEvent, NodeKind, Process};

fn key(text: &str) -> Result<ElementId, Reject> {
    ElementId::parse(text).map_err(|_| Reject::InvalidTarget)
}

fn state() -> Result<Controls, Reject> {
    let kind = NodeKind::Intermediate(IntermediateEvent::MessageCatch);
    let event = FlowNode::placed(
        key("Event")?,
        kind,
        Some("待機"),
        kind.initial_bounds(50., 50.)?,
    )?;
    let p = Process::new(Some(key("Main")?), None, vec![])
        .with_nodes(vec![event])
        .created_message(key("Used")?, "結果")?
        .created_message(key("Other")?, "結果")?
        .assigned_message(None, &key("Event")?, Some(&key("Used")?))?;
    let mut e = Editor::new(
        Sheet::new(p.clone(), false, false),
        Box::new(move |_, r| {
            let Drawing::Edit(Edit::SetMessage {
                node,
                target: Target::Create("観測"),
            }) = r
            else {
                return Err("unexpected");
            };
            let id = key("Next").map_err(|_| "id")?;
            let next = p
                .created_message(id.clone(), "観測")
                .and_then(|q| q.assigned_message(None, node, Some(&id)))
                .map_err(|_| "message")?;
            Ok(Sheet::new(next, true, false))
        }),
    );
    e.selected = Some(key("Event")?);
    let mut s = Controls::initial();
    s.width = 680;
    s.height = 420;
    s.modal = MessagePicker::modal(&e, Action::Draw(Tool::Canvas));
    s.editor = Some(e);
    Ok(s)
}

#[test]
fn message_picker_only_offers_unused_declarations_for_removal() -> Result<(), Reject> {
    let mut s = state()?;
    let cursor = s.cursor().ok_or(Reject::InvalidTarget)?;
    assert_eq!(cursor.len(), 5);
    let used = s.list_row(2).ok_or(Reject::InvalidTarget)?;
    assert!(used.0.contains("✓") && used.1.contains("Used"));
    let c = s
        .modal
        .as_mut()
        .and_then(Modal::choice_cursor)
        .ok_or(Reject::InvalidTarget)?;
    c.select(Action::ListPage(true));
    c.select(Action::ListRow(1));
    assert!(s.target_action(Action::Accept));
    assert!(s.focus == Action::Dismiss);
    let m = s.modal.as_ref().ok_or(Reject::InvalidTarget)?;
    assert!(m.message.contains("Other"));
    assert!(m.target_list().is_none());
    Ok(())
}

#[test]
fn message_picker_confirms_only_this_event_and_checks_the_name() -> Result<(), Reject> {
    let mut s = state()?;
    let c = s
        .modal
        .as_mut()
        .and_then(Modal::choice_cursor)
        .ok_or(Reject::InvalidTarget)?;
    c.select(Action::ListRow(0));
    assert!(s.target_action(Action::Accept));
    assert!(s.target_action(Action::Accept));
    assert!(s.focus == Action::Field);
    s.modal
        .as_mut()
        .and_then(|m| m.input.as_mut())
        .ok_or(Reject::InvalidTarget)?
        .replace("観測");
    assert!(s.target_action(Action::Accept));
    assert!(s.focus == Action::Dismiss);
    assert!(s.target_action(Action::Accept));
    let e = s.drawing().ok_or(Reject::InvalidTarget)?;
    assert_eq!(
        e.node().and_then(FlowNode::message_ref),
        Some(&key("Next")?)
    );
    assert!(e.message_label().contains("観測"));
    Ok(())
}
