use super::*;
use crate::{Sheet, controls::Controls, tool::Tool};
use alloc::{boxed::Box, vec};
use flow_domain::Process;
type Test<T = ()> = Result<T, &'static str>;

fn id(s: &str) -> Test<ElementId> {
    ElementId::parse(s).map_err(|_| "id")
}

fn fixture() -> Test<Controls> {
    let root = |name: &str| -> Test<RootDefinition> {
        Ok(RootDefinition::Store {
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
    let mut e = Editor::new(
        Sheet::new(p, false, false),
        Box::new(|_, _| Err("unexpected")),
    );
    e.selected = Some(key);
    let mut s = Controls::initial();
    s.modal = Modal::store_list(&e, Action::Draw(Tool::Canvas));
    s.editor = Some(e);
    Ok(s)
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
    p.select(Action::StorePage(true));
    assert_eq!(p.value(), "c");
    assert!(!p.enabled(Action::StoreRow(2)));
    p.select(Action::StoreRow(2));
    assert_eq!(p.value(), "c");
    p.select(Action::StoreRow(1));
    assert_eq!(p.value(), "d");
    p.select(Action::StorePage(false));
    assert_eq!(p.value(), "");
    assert_eq!(p.position(), "1 / 5");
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
        assert!(p.key(key));
        assert_eq!(p.value(), expected);
    }
    assert!(!p.key(VK::ESCAPE));
    assert_eq!(s.editor.as_ref().and_then(Editor::store_target), Some("b"));
    Ok(())
}

#[test]
fn store_picker_only_hits_modal_with_unique_accessible_targets() -> Test {
    let mut s = fixture()?;
    for (w, h) in [(680, 420), (700, 590), (1180, 720)] {
        s.width = w;
        s.height = h;
        let [x, y, width, height] = StorePicker::frame(w, h);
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
