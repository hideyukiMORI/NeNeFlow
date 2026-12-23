use super::*;
use crate::{Sheet, controls::Controls};
use alloc::{boxed::Box, vec};
use flow_domain::{DiagramRejection as Reject, ElementId, Process};
use winsafe::co::VK;

fn state() -> Result<Controls, Reject> {
    let id = ElementId::parse("Main").map_err(|_| Reject::InvalidTarget)?;
    let p = Process::new(Some(id), None, vec![]);
    let e = Editor::new(
        Sheet::new(p, false, false),
        Box::new(|_, _| Err("unexpected edit")),
    );
    let mut s = Controls::initial();
    s.width = 680;
    s.height = 420;
    s.editor = Some(e);
    Ok(s)
}

#[test]
fn event_picker_uses_one_palette_row_and_keeps_direct_catch() -> Result<(), Reject> {
    let mut s = state()?;
    let size = (680, 420);
    let [x, y, w, h] = Tool::Events.bounds(size.0, size.1);
    assert!(s.press(x + w / 2, y + h / 2));
    assert!(s.release(x + w / 2, y + h / 2) == Some(Action::Draw(Tool::Events)));
    let e = s.drawing().ok_or(Reject::InvalidTarget)?;
    assert!(e.key(VK::CHAR_E, size) == Some(Tool::CATCH));
    assert!(e.key(VK::CHAR_H, size) == Some(Tool::Events));
    Ok(())
}

#[test]
fn event_picker_distinguishes_all_roles_across_pages() -> Result<(), Reject> {
    for (index, (kind, hint)) in EVENTS.iter().enumerate() {
        let mut s = state()?;
        let e = s.drawing().ok_or(Reject::InvalidTarget)?;
        let mut m = EventPicker::modal(e, Action::Draw(Tool::Events));
        let cursor = m.choice_cursor().ok_or(Reject::InvalidTarget)?;
        for _ in 0..index {
            cursor.key(VK::DOWN);
        }
        let local = index - cursor.start();
        let choice = m
            .target_list()
            .and_then(|p| p.row(local))
            .ok_or(Reject::InvalidTarget)?;
        assert_eq!(choice.1, *hint);
        s.modal = Some(m);
        assert!(s.target_action(Action::Accept));
        let e = s.drawing().ok_or(Reject::InvalidTarget)?;
        assert!(e.tool == Tool::Place(*kind));
        assert!(e.prompt(Tool::Canvas).is_some());
        assert!(e.document().nodes().is_empty());
        let m = EventPicker::modal(e, Action::Draw(Tool::Events));
        assert_eq!(
            m.target_list()
                .ok_or(Reject::InvalidTarget)?
                .cursor()
                .chosen,
            index
        );
    }
    Ok(())
}
