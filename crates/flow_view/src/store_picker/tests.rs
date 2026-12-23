use super::*;
use crate::modal::Modal;
use crate::{Sheet, controls::Controls, tool::Tool};
use alloc::{boxed::Box, vec};
use flow_domain::Process;
use winsafe::co::VK;
type Test<T = ()> = Result<T, &'static str>;

fn id(s: &str) -> Test<ElementId> {
    ElementId::parse(s).map_err(|_| "id")
}

fn fixture() -> Test<Controls> {
    let root = |name: &str| -> Test<RootDefinition> {
        Ok(RootDefinition::Store {
            attributes: flow_domain::StoreAttributes::EMPTY,
            id: id(name)?,
            name: Some("倉庫".into()),
        })
    };
    let key = id("ref")?;
    let p = Process::new(Some(id("proc")?), None, vec![])
        .with_roots(
            vec![
                root("a")?,
                RootDefinition::Message {
                    id: id("msg")?,
                    name: None,
                },
            ],
            vec![root("b")?, root("c")?, root("d")?],
        )
        .placed_store(key.clone(), Some("控え"), (0., 0.))
        .map_err(|_| "place")?
        .with_store_target(&key, Some(&id("b")?))
        .map_err(|_| "target")?;
    let process = core::cell::RefCell::new(p.clone());
    let mut e = Editor::new(
        Sheet::new(p, false, false),
        Box::new(move |_, request| {
            let crate::Drawing::Edit(flow_domain::Edit::SetStoreAttribute { id, field }) = request
            else {
                return Err("unexpected");
            };
            let mut p = process.borrow_mut();
            *p = p.with_store_attribute(id, field).map_err(|_| "invalid")?;
            Ok(Sheet::new(p.clone(), true, false))
        }),
    );
    e.selected = Some(key);
    let mut s = Controls::initial();
    s.modal = Modal::store_list(&e, Action::Draw(Tool::Canvas));
    s.editor = Some(e);
    Ok(s)
}

fn manager() -> Test<Controls> {
    let mut s = fixture()?;
    let e = s.editor.as_ref().ok_or("editor")?;
    let previous = Action::Draw(Tool::ManageStores);
    s.modal = Modal::store_manager(e, previous);
    Ok(s)
}

fn prompt(s: &mut Controls, field: StoreSetting) -> Test<Modal> {
    s.modal
        .take()
        .and_then(|m| m.store_prompt(Action::StoreSetting(field), s.text()))
        .ok_or("prompt")
}
fn attributes(s: &Controls) -> Test<&flow_domain::StoreAttributes> {
    Ok(&s
        .stores()
        .and_then(StorePicker::chosen_store)
        .ok_or("store")?
        .attributes)
}
fn edit_text(s: &mut Controls, field: StoreSetting, value: &str) -> Test {
    let mut m = prompt(s, field)?;
    m.input.as_mut().ok_or("input")?.set(value);
    s.finish_store_setting(m, Action::Accept);
    Ok(())
}
#[test]
fn store_management_settings_restore_page_and_keep_capacity() -> Test {
    let mut s = manager()?;
    let p = s
        .modal
        .as_mut()
        .and_then(|m| m.stores.as_mut())
        .ok_or("picker")?;
    p.cursor.key(VK::END);
    edit_text(&mut s, StoreSetting::Capacity, "+0042")?;
    assert_eq!(s.stores().map(StorePicker::value), Some("d"));
    for value in [Some(true), Some(false), None] {
        let mut m = prompt(&mut s, StoreSetting::Unlimited)?;
        m.unlimited = value;
        s.finish_store_setting(m, Action::Accept);
        let attrs = attributes(&s)?;
        assert_eq!(attrs.capacity(), Some("42"));
        assert_eq!(attrs.unlimited, value);
        assert!(s.focus == Action::StoreSetting(StoreSetting::Unlimited));
    }
    edit_text(&mut s, StoreSetting::Capacity, "")?;
    assert_eq!(attributes(&s)?.capacity(), None);
    Ok(())
}

#[test]
fn store_management_read_only_cannot_submit_attributes() -> Test {
    let mut s = manager()?;
    let mut m = prompt(&mut s, StoreSetting::Unlimited)?;
    m.unlimited = Some(true);
    let e = s.editor.as_mut().ok_or("editor")?;
    e.sheet.process = e.sheet.process.clone().into_review_only();
    let before = e.sheet.process.clone();
    assert!(!e.visible(Tool::ManageStores));
    assert!(StorePicker::management(e).is_none());
    s.finish_store_setting(m, Action::Accept);
    assert_eq!(s.editor.as_ref().ok_or("editor")?.sheet.process, before);
    Ok(())
}

#[test]
fn store_management_accessible_settings_in_all_languages() -> Test {
    let mut s = manager()?;
    edit_text(&mut s, StoreSetting::Capacity, "41")?;
    for lang in crate::Language::ALL {
        s.editor.as_mut().ok_or("editor")?.set_language(lang);
        let tree = crate::accessible::tree_at_scale(&s, 1.5);
        let key = Action::StoreSetting(StoreSetting::Capacity).node_id();
        let node = &tree
            .nodes
            .iter()
            .find(|(id, _)| *id == key)
            .ok_or("capacity")?
            .1;
        let expected = alloc::format!("b {} 41", lang.text().capacity);
        assert_eq!(node.label(), Some(expected.as_str()));
        assert_eq!(node.role(), accesskit::Role::Button);
        let bounds = node.bounds().ok_or("bounds")?;
        assert_eq!(bounds.x1 - bounds.x0, 216.);
        assert_eq!(bounds.y1 - bounds.y0, 84.);
    }
    Ok(())
}

#[test]
fn store_management_accessible_three_choices() -> Test {
    let mut s = manager()?;
    let mut m = prompt(&mut s, StoreSetting::Unlimited)?;
    m.unlimited = Some(false);
    s.modal = Some(m);
    let tree = crate::accessible::tree_at_scale(&s, 1.);
    for value in [None, Some(true), Some(false)] {
        let key = Action::StoreChoice(value).node_id();
        let node = &tree
            .nodes
            .iter()
            .find(|(id, _)| *id == key)
            .ok_or("choice")?
            .1;
        assert_eq!(node.role(), accesskit::Role::RadioButton);
        assert_eq!(
            node.toggled(),
            Some(accesskit::Toggled::from(value == Some(false)))
        );
        assert_eq!(
            node.label(),
            Some(StoreSetting::choice_label(value, s.text()))
        );
    }
    Ok(())
}

#[test]
fn store_management_invalid_capacity_stays_editable() -> Test {
    let mut s = manager()?;
    edit_text(&mut s, StoreSetting::Capacity, "4.2")?;
    let m = s.modal.take().ok_or("input")?;
    assert_eq!(m.value(), Some("4.2"));
    assert_eq!(m.feedback(s.text()), s.text().integer_hint);
    assert!(s.focus == Action::Field);
    s.finish_store_setting(m, Action::Dismiss);
    assert_eq!(attributes(&s)?.capacity(), None);
    Ok(())
}

#[test]
fn store_management_declared_state_independent_of_reference() -> Test {
    let mut s = manager()?;
    edit_text(&mut s, StoreSetting::State, "完了")?;
    let m = prompt(&mut s, StoreSetting::State)?;
    assert_eq!(m.value(), Some("完了"));
    s.finish_store_setting(m, Action::Dismiss);
    assert!(attributes(&s)?.state.is_some());
    assert_eq!(s.editor.as_ref().ok_or("editor")?.state_name(), "");
    edit_text(&mut s, StoreSetting::State, "")?;
    assert!(attributes(&s)?.state.is_none());
    Ok(())
}

#[test]
fn store_management_choices_require_acceptance() -> Test {
    let mut s = manager()?;
    let mut m = prompt(&mut s, StoreSetting::Unlimited)?;
    assert!(m.limit_key(VK::UP) == Some(Action::StoreChoice(None)));
    assert!(m.limit_key(VK::DOWN) == Some(Action::StoreChoice(Some(true))));
    m.unlimited = Some(true);
    assert!(m.limit_key(VK::DOWN) == Some(Action::StoreChoice(Some(false))));
    assert_eq!(m.accept_label(s.text()), s.text().accept);
    s.modal = Some(m);
    for &a in s.actions() {
        let [x, y, w, h] = a.bounds(680, 420);
        assert!(Action::find(s.actions(), 680, 420, (x + w / 2, y + h / 2)) == Some(a));
        assert_eq!(Action::all_actions().filter(|&i| i == a).count(), 1);
    }
    let m = s.modal.take().ok_or("menu")?;
    s.finish_store_setting(m, Action::Dismiss);
    assert_eq!(attributes(&s)?.unlimited, None);
    Ok(())
}
#[test]
fn store_management_used_store_allows_rename_but_not_deletion() -> Test {
    let mut s = manager()?;
    let t = s.text();
    assert!(s.actions() == StorePicker::MANAGEMENT);
    assert!(!s.enabled(Action::StoreDelete));
    let m = s.modal.as_mut().ok_or("manager")?;
    assert_eq!(m.accept_label(t), t.store_rename);
    assert!(m.store_prompt(Action::StoreDelete, t).is_none());
    let rename = m.store_prompt(Action::Accept, t).ok_or("rename")?;
    assert_eq!(rename.value(), Some("倉庫"));
    assert_eq!(rename.store_id, Some(id("b")?));
    let p = m.stores.as_mut().ok_or("list")?;
    assert_eq!(p.cursor.position(), "2 / 4");
    assert_eq!(p.chosen_store().map(|item| item.count), Some(1));
    Ok(())
}
#[test]
fn store_management_unused_confirmation() -> Test {
    let mut s = manager()?;
    let t = s.text();
    let m = s.modal.as_mut().ok_or("manager")?;
    let p = m.stores.as_mut().ok_or("list")?;
    assert!(p.cursor.key(VK::HOME));
    assert_eq!(p.value(), "a");
    assert!(m.store_prompt(Action::Dismiss, t).is_none());
    let confirm = m.store_prompt(Action::StoreDelete, t).ok_or("confirm")?;
    assert_eq!(confirm.store_id, Some(id("a")?));
    check_confirmation(&confirm, t);
    assert!(s.enabled(Action::StoreDelete));
    Ok(())
}
fn check_confirmation(confirm: &Modal, t: &crate::canvas_text::CanvasText) {
    assert!(confirm.previous == Action::Draw(Tool::ManageStores));
    assert!(confirm.value().is_none());
    assert!(!confirm.unsaved());
    assert!(confirm.message.contains("倉庫"));
    assert!(confirm.message.contains("ID   a"));
    assert_eq!(confirm.title, t.remove_store);
    assert_eq!(confirm.accept_label(t), t.delete);
}
#[test]
fn store_management_hit_areas() -> Test {
    let mut s = manager()?;
    s.modal
        .as_mut()
        .and_then(|m| m.stores.as_mut())
        .ok_or("list")?
        .cursor
        .select(Action::ListRow(0));
    for (w, h) in [(680, 420), (1180, 720)] {
        s.width = w;
        s.height = h;
        for &a in s.actions() {
            let [x, y, width, height] = a.bounds(w, h);
            assert!(s.hit(x, y) == Some(a) && s.hit(x + width - 1, y + height - 1) == Some(a));
            assert_eq!(Action::all_actions().filter(|&item| item == a).count(), 1);
        }
    }
    Ok(())
}

#[test]
fn store_picker_selection_and_paging_preserve_ids() -> Test {
    let mut s = fixture()?;
    let p = s
        .modal
        .as_mut()
        .and_then(|m| m.stores.as_mut())
        .ok_or("list")?;
    assert_eq!(p.value(), "b");
    assert_eq!(
        p.row(2, "未設定"),
        Some(("✓  倉庫".into(), "ID   b".into()))
    );
    assert_eq!(p.row(1, "未設定"), Some(("倉庫".into(), "ID   a".into())));
    p.cursor.select(Action::ListPage(true));
    assert_eq!(p.value(), "c");
    assert!(!p.enabled(Action::ListRow(2)));
    p.cursor.select(Action::ListRow(2));
    assert_eq!(p.value(), "c");
    p.cursor.select(Action::ListRow(1));
    assert_eq!(p.value(), "d");
    p.cursor.select(Action::ListPage(false));
    assert_eq!(p.value(), "");
    assert_eq!(p.cursor.position(), "1 / 5");
    Ok(())
}

#[test]
fn store_picker_keyboard_stops_at_edges_and_skips_other_roots() -> Test {
    let mut s = fixture()?;
    let p = s
        .modal
        .as_mut()
        .and_then(|m| m.stores.as_mut())
        .ok_or("list")?;
    for (key, expected) in [
        (VK::HOME, ""),
        (VK::UP, ""),
        (VK::DOWN, "a"),
        (VK::DOWN, "b"),
        (VK::NEXT, "d"),
        (VK::DOWN, "d"),
        (VK::PRIOR, "a"),
        (VK::END, "d"),
    ] {
        assert!(p.cursor.key(key));
        assert_eq!(p.value(), expected);
    }
    assert!(!p.cursor.key(VK::ESCAPE));
    assert_eq!(s.editor.as_ref().and_then(Editor::store_target), Some("b"));
    Ok(())
}

#[test]
fn store_picker_only_hits_modal_with_unique_accessible_targets() -> Test {
    let mut s = fixture()?;
    for (w, h) in [(680, 420), (700, 590), (1180, 720)] {
        s.width = w;
        s.height = h;
        let [x, y, width, height] = ListCursor::frame(w, h);
        assert!(x >= 0 && y >= 0 && x + width <= w && y + height <= h);
        assert!(!s.enabled(Action::Draw(Tool::Canvas)));
        for &a in s.actions() {
            let [l, t, aw, ah] = a.bounds(w, h);
            assert!(s.hit(l, t) == Some(a) && s.hit(l + aw - 1, t + ah - 1) == Some(a));
            assert!(a.node_id().0 > 0);
            assert_eq!(Action::all_actions().filter(|&item| item == a).count(), 1);
        }
    }
    Ok(())
}
