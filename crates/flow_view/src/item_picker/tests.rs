use super::*;
use crate::{Sheet, controls::Controls};
use alloc::boxed::Box;
use flow_domain::{DataPlacement, DiagramRejection as Reject};

fn key(text: &str) -> Result<ElementId, Reject> {
    ElementId::parse(text).map_err(|_| Reject::InvalidTarget)
}

fn state() -> Result<Controls, Reject> {
    let p = Process::new(Some(key("Main")?), None, vec![])
        .placed_data(
            (key("Doc")?, key("Ref")?),
            DataPlacement {
                name: Some("記録"),
                state: None,
                collection: true,
                x: 50.,
                y: 50.,
            },
        )?
        .created_item(key("Batch")?, Kind::Physical, true)?
        .created_item(key("Single")?, Kind::Information, false)?
        .assigned_item(None, &key("Doc")?, Some(&key("Batch")?))?;
    let mut e = Editor::new(
        Sheet::new(p.clone(), false, false),
        Box::new(move |_, r| {
            let Drawing::Edit(Edit::Item(Change::Assign { target, subject })) = r else {
                return Err("unexpected");
            };
            let next = p.assigned_item(None, target, subject).map_err(|_| "item")?;
            Ok(Sheet::new(next, true, false))
        }),
    );
    e.selected = Some(key("Ref")?);
    let mut s = Controls::initial();
    s.width = 680;
    s.height = 420;
    s.modal = Some(ItemPicker::modal(&e, Action::Draw(Tool::Canvas)));
    s.editor = Some(e);
    Ok(s)
}

fn picker(s: &Controls) -> Result<&crate::target_picker::TargetPicker, Reject> {
    s.modal
        .as_ref()
        .and_then(Modal::target_list)
        .ok_or(Reject::InvalidTarget)
}

fn select(s: &mut Controls, row: usize) -> Result<(), Reject> {
    s.modal
        .as_mut()
        .and_then(Modal::choice_cursor)
        .ok_or(Reject::InvalidTarget)?
        .select(Action::ListRow(row));
    assert!(s.target_action(Action::Accept));
    Ok(())
}

#[test]
fn item_picker_matches_selected_reference_and_confirms_without_retyping() -> Result<(), Reject> {
    let mut s = state()?;
    assert_eq!(picker(&s)?.cursor().chosen, 2);
    assert!(s.target_action(Action::Accept));
    select(&mut s, 0)?;
    assert!(s.focus == Action::Dismiss);
    assert!(s.target_action(Action::Dismiss));
    assert_eq!(picker(&s)?.cursor().chosen, 0);
    assert!(s.target_action(Action::Accept));
    assert!(s.target_action(Action::Accept));
    let p = s.editor.as_ref().ok_or(Reject::InvalidTarget)?.document();
    assert_eq!(p.item_usage().get(&key("Batch")?), Some(&2));
    Ok(())
}

#[test]
fn item_picker_filters_collection_and_protects_used_types() -> Result<(), Reject> {
    let mut s = state()?;
    select(&mut s, 1)?;
    let p = picker(&s)?;
    assert_eq!(p.cursor().len(), 4);
    let first = p.row(0).ok_or(Reject::InvalidTarget)?;
    assert!(first.0.contains("Batch"));
    assert!(first.0.contains("集合"));
    assert!(s.target_action(Action::Dismiss));
    select(&mut s, 0)?;
    let p = picker(&s)?;
    assert_eq!(p.cursor().len(), 5);
    assert!(p.row(0).ok_or(Reject::InvalidTarget)?.0.contains("Single"));
    assert!(s.target_action(Action::Dismiss));
    assert!(!s.target_action(Action::Dismiss));
    Ok(())
}

#[test]
fn item_picker_header_hit_and_keyboard_at_minimum_size() -> Result<(), Reject> {
    let mut s = state()?;
    s.modal = None;
    let t = Tool::Items;
    let [x, y, w, h] = t.bounds(680, 420);
    let [a, _, b, _] = Tool::ManageStores.bounds(680, 420);
    assert!(x >= a + b);
    let e = s.drawing().ok_or(Reject::InvalidTarget)?;
    assert!(e.key(winsafe::co::VK::CHAR_Y, (680, 420)) == Some(t));
    assert!(s.press(x + w / 2, y + h / 2));
    assert!(s.release(x + w / 2, y + h / 2) == Some(Action::Draw(t)));
    Ok(())
}
