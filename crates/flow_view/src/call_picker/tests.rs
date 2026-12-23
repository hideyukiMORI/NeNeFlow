use super::*;
use crate::{Drawing, Sheet, controls::Controls};
use alloc::{boxed::Box, vec};
use flow_domain::{DiagramRejection as Reject, Process};
use winsafe::co::VK;

fn id(name: &str) -> Result<ElementId, Reject> {
    ElementId::parse(name).map_err(|_| Reject::InvalidTarget)
}

fn state() -> Result<Controls, Reject> {
    let p = Process::new(Some(id("Main")?), None, vec![])
        .created_target(id("Detail")?, Kind::Process, "準備")?
        .created_target(id("Other")?, Kind::UserTask, "準備")?;
    let target = p.call_targets().nth(1).ok_or(Reject::InvalidTarget)?;
    let p = p.placed_call(id("Run")?, (40., 60.), target)?;
    let sheet = Sheet::new(p.clone(), false, false);
    let mut e = Editor::new(
        sheet,
        Box::new(move |_, request| {
            if let Drawing::Edit(Edit::OnPage(key, edit)) = request {
                assert_eq!(key.as_str(), "Detail");
                assert!(matches!(*edit, Edit::Cancel));
            } else if let Drawing::Edit(Edit::AssignCall {
                target: CallTarget::Create(Kind::Process, "記録"),
                ..
            }) = request
            {
                let changed = p
                    .created_target(id("New").map_err(|_| "id")?, Kind::Process, "記録")
                    .map_err(|_| "create")?;
                let changed = changed
                    .assigned_call(
                        &id("Run").map_err(|_| "id")?,
                        &id("New").map_err(|_| "id")?,
                        Kind::Process,
                    )
                    .map_err(|_| "call")?;
                return Ok(Sheet::new(changed, true, false));
            } else {
                return Err("unexpected");
            }
            Ok(Sheet::new(p.clone(), false, false))
        }),
    );
    e.selected = Some(id("Run")?);
    let mut s = Controls::initial();
    s.width = 680;
    s.height = 420;
    s.editor = Some(e);
    Ok(s)
}

#[test]
fn call_navigation_returns_to_selection_and_routes_edits() -> Result<(), Reject> {
    let mut s = state()?;
    let size = (s.width, s.height);
    let e = s.drawing().ok_or(Reject::InvalidTarget)?;
    assert!(e.key(VK::F8, size) == Some(Tool::CallPage));
    let original = e.document().clone();
    e.activate(Tool::CallPage, size, None);
    assert_eq!(e.sheet.process.id(), Some(&id("Detail")?));
    assert!(e.apply(Drawing::Edit(Edit::Cancel)));
    assert_eq!(e.sheet.process.id(), Some(&id("Detail")?));
    e.key(VK::ESCAPE, size);
    assert_eq!(e.selected, Some(id("Run")?));
    assert_eq!(e.sheet.process, original);
    assert!(!e.sheet.dirty);
    Ok(())
}

#[test]
fn call_choices_keep_same_named_targets_distinct() -> Result<(), Reject> {
    let mut s = state()?;
    let e = s.drawing().ok_or(Reject::InvalidTarget)?;
    s.modal = Some(CallPicker::modal(
        e,
        Tool::CallTarget,
        Action::Draw(Tool::Canvas),
    ));
    let first = s.list_row(0).ok_or(Reject::InvalidTarget)?;
    let second = s.list_row(1).ok_or(Reject::InvalidTarget)?;
    assert!(first.0.contains("✓") && first.1.contains("Detail"));
    assert!(second.0.contains("準備") && second.1.contains("Other"));
    let m = s.modal.as_mut().ok_or(Reject::InvalidTarget)?;
    let c = m.choice_cursor().ok_or(Reject::InvalidTarget)?;
    c.select(Action::ListRow(1));
    assert!(s.target_action(Action::Accept));
    let m = s.modal.as_ref().ok_or(Reject::InvalidTarget)?;
    assert!(m.message.contains("Detail") && m.message.contains("Other"));
    assert!(m.target_list().is_none());
    Ok(())
}
#[test]
fn call_confirm_uses_the_name_once() -> Result<(), Reject> {
    let mut s = state()?;
    let e = s.drawing().ok_or(Reject::InvalidTarget)?;
    let mut m = CallPicker::modal(e, Tool::CallTarget, Action::Draw(Tool::Canvas));
    m.choice_cursor()
        .ok_or(Reject::InvalidTarget)?
        .key(VK::HOME);
    s.modal = Some(m);
    assert!(s.target_action(Action::Accept));
    s.modal
        .as_mut()
        .and_then(|m| m.input.as_mut())
        .ok_or(Reject::InvalidTarget)?
        .replace("記録");
    assert!(s.target_action(Action::Accept));
    assert!(s.modal.as_ref().is_some_and(|m| m.message.contains("記録")));
    assert!(s.target_action(Action::Accept));
    assert!(s.modal.is_none());
    let e = s.drawing().ok_or(Reject::InvalidTarget)?;
    assert_eq!(e.target(), Some(&id("New")?));
    Ok(())
}
