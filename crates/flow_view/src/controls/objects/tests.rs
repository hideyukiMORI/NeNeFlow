use super::*;
use crate::{Sheet, editor::Editor};
use alloc::{boxed::Box, vec};
use flow_domain::{DataPlacement, Edit, ElementId, Process};

type Test<T = ()> = Result<T, &'static str>;
fn id(s: &str) -> Test<ElementId> {
    ElementId::parse(s).map_err(|_| "id")
}
const PREVIOUS: Action = Action::Draw(Tool::Definition);

fn open() -> Test<Controls> {
    let p = Process::new(Some(id("p")?), None, vec![])
        .placed_data(
            (id("obj")?, id("ref1")?),
            DataPlacement {
                name: Some("書類"),
                state: Some("受付"),
                collection: false,
                x: 100.,
                y: 120.,
            },
        )
        .map_err(|_| "fixture")?;
    let process = core::cell::RefCell::new(p.clone());
    let mut e = Editor::new(
        Sheet::new(p, false, false),
        Box::new(move |_, request| {
            let crate::Drawing::Edit(edit) = request else {
                return Err("edit");
            };
            let mut p = process.borrow_mut();
            *p = if let Edit::PlaceReference { object, name, x, y } = edit {
                p.placed_object_reference(object, id("ref2")?, (name, x, y))
            } else if let Edit::ChangeObject { id, field } = edit {
                p.changed_object(id, field)
            } else {
                return Err("unexpected");
            }
            .map_err(|_| "change")?;
            Ok(Sheet::new(p.clone(), true, false))
        }),
    );
    assert!(!e.visible(Tool::Definition));
    e.selected = Some(id("ref1")?);
    let mut s = Controls::initial();
    s.width = 700;
    s.height = 590;
    s.editor = Some(e);
    let [x, y, w, h] = PREVIOUS.bounds(s.width, s.height);
    assert!(s.hit(x + w / 2, y + h / 2) == Some(PREVIOUS));
    s.modal = Modal::definition(s.editor.as_ref().ok_or("editor")?, PREVIOUS);
    s.focus = Action::Accept;
    Ok(s)
}

fn click(s: &mut Controls, a: Action) {
    let [x, y, w, h] = a.bounds(s.width, s.height);
    assert!(s.press(x + w / 2, y + h / 2));
    assert!(s.release(x + w / 2, y + h / 2) == Some(a));
    assert!(s.object_action(a));
}

fn preview(s: &mut Controls, name: &str) -> Test {
    click(s, Action::Accept);
    s.modal
        .as_mut()
        .and_then(|m| m.input.as_mut())
        .ok_or("input")?
        .set(name);
    click(s, Action::Accept);
    assert!(s.focus == Action::Dismiss);
    assert!(!s.enabled(Action::AddReference));
    Ok(())
}

#[test]
fn cancel_keeps_old_definition() -> Test {
    let mut s = open()?;
    preview(&mut s, "明細")?;
    let m = s.modal.as_ref().ok_or("confirm")?;
    assert!(m.message.contains("書類\n→  明細") && m.message.contains("obj"));
    click(&mut s, Action::Dismiss);
    assert_eq!(s.list_row(0).ok_or("name")?.1, "書類");
    Ok(())
}

#[test]
fn edit_all_definition_fields() -> Test {
    let mut s = open()?;
    preview(&mut s, "提出物")?;
    click(&mut s, Action::Accept);
    assert_eq!(s.list_row(0).ok_or("name")?.1, "提出物");
    assert!(s.object_key(VK::DOWN));
    preview(&mut s, "検証中")?;
    click(&mut s, Action::Accept);
    assert_eq!(s.list_row(1).ok_or("state")?.1, "検証中");
    check_collection(s)
}

fn check_collection(mut s: Controls) -> Test {
    click(&mut s, Action::ListRow(2));
    click(&mut s, Action::Accept);
    let m = s.modal.as_mut().ok_or("kind")?;
    assert!(m.choosing_boolean());
    m.choice = Some(true);
    click(&mut s, Action::Accept);
    assert!(s.focus == Action::Dismiss);
    click(&mut s, Action::Accept);
    click(&mut s, Action::Dismiss);
    assert!(s.focus == PREVIOUS);
    let e = s.drawing().ok_or("editor")?;
    assert_eq!(e.state_name(), "受付");
    assert!(e.definition().is_some_and(DataItem::is_collection));
    assert!(matches!(e.data_reference(),Some(DataItem::Reference{name:Some(n),..}) if n=="書類"));
    Ok(())
}

#[test]
fn cancel_placement_started_by_key() -> Test {
    let mut s = open()?;
    assert!(s.object_key(VK::INSERT));
    let e = s.drawing().ok_or("editor")?;
    assert_eq!(e.sharing, Some(id("obj")?));
    e.cancel();
    assert!(e.sharing.is_none());
    Ok(())
}

#[test]
fn placement_creates_only_one_reference() -> Test {
    let mut s = open()?;
    click(&mut s, Action::AddReference);
    let e = s.drawing().ok_or("editor")?;
    e.motion((340, 220));
    e.activate(Tool::Canvas, (700, 590), Some("別名"));
    assert_eq!(e.selected, Some(id("ref2")?));
    assert_eq!(e.reference_count(), 2);
    assert_eq!(e.state_name(), "");
    assert!(!e.available(Tool::Collection));
    assert!(e.available(Tool::DataState));
    assert!(e.sharing.is_none());
    let m = Modal::definition(e, PREVIOUS).ok_or("list")?;
    assert!(m.object_list().ok_or("panel")?.reference.contains("別名"));
    Ok(())
}

#[test]
fn stale_dialog_cannot_apply_while_saving() -> Test {
    let mut s = open()?;
    preview(&mut s, "変更")?;
    s.editor.as_mut().ok_or("editor")?.sheet.status = crate::FileStatus::Saving;
    click(&mut s, Action::Accept);
    assert!(s.modal.is_none());
    let e = s.drawing().ok_or("editor")?;
    assert!(Modal::definition(e, PREVIOUS).is_none());
    assert!(matches!(e.definition(),Some(DataItem::Object{name:Some(n),..}) if n=="書類"));
    Ok(())
}
