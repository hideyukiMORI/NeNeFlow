use super::{Artifact, Editor, ElementId, Tool};
use crate::{Sheet, action::Action, controls::Controls, modal::Modal};
use alloc::boxed::Box;
use flow_domain::{FlowNode, NodeKind, Process};

type Test<T = ()> = Result<T, &'static str>;
fn id(s: &str) -> Test<ElementId> {
    ElementId::parse(s).map_err(|_| "id")
}
fn editor() -> Test<Editor> {
    let kind = NodeKind::Task;
    let area = kind.initial_bounds(0., 25.).map_err(|_| "area")?;
    let task = FlowNode::placed(id("task")?, kind, Some("開始"), area).map_err(|_| "task")?;
    let p = Process::new(Some(id("p")?), None, alloc::vec![])
        .with_nodes(alloc::vec![task])
        .placed_annotation(id("note")?, "注意\n確認", (200., 200.))
        .map_err(|_| "note")?
        .associated(id("edge")?, &id("task")?, &id("note")?)
        .map_err(|_| "line")?;
    Ok(Editor::new(
        Sheet::new(p, false, false),
        Box::new(|_, _| Err("unexpected")),
    ))
}

#[test]
fn annotation_selects_dotted_line_and_limits_actions() -> Test {
    let mut e = editor()?;
    let edge = id("edge")?;
    let layout = e
        .sheet
        .process
        .annotation_line(&edge)
        .and_then(Artifact::layout)
        .ok_or("layout")?;
    let (a, b) = (&layout.points()[0], &layout.points()[1]);
    let (x, y) = e.view.screen((a.x() + b.x()) / 2., (a.y() + b.y()) / 2.);
    e.pick(e.hit((x.round() as i32, y.round() as i32)));
    assert_eq!(e.selected, Some(edge));
    assert!(!e.available(Tool::Name));
    assert_eq!(e.hint(), e.text().io_unlink);
    assert!(e.confirm(Tool::Delete).is_some());
    e.pick(e.hit((360, 308)));
    assert_eq!(e.selected, Some(id("note")?));
    assert!(e.available(Tool::Name));
    assert!(!e.available(Tool::Associate));
    assert!(e.confirm(Tool::Delete).is_some_and(|s| s.contains('1')));
    Ok(())
}

#[test]
fn annotation_modal_uses_all_rows_but_leaves_buttons_free() -> Test {
    let mut s = Controls::initial();
    (s.width, s.height) = (680, 420);
    let mut e = editor()?;
    e.selected = Some(id("note")?);
    let (title, body) = e.prompt(Tool::Name).ok_or("prompt")?;
    let mut m = Modal::edit(Tool::Name, title, body, Action::Draw(Tool::Name));
    m.input.as_mut().ok_or("input")?.multiline = e.note_input(Tool::Name);
    assert!(m.insert_break());
    assert_eq!(m.value(), Some("\n"));
    s.editor = Some(e);
    s.modal = Some(m);
    let [x, y, w, h] = s.field_bounds();
    assert!(y >= 0 && s.hit(x + 2, y + 2) == Some(Action::Field));
    assert!(s.hit(x + w - 1, y + h - 1) == Some(Action::Field));
    for a in [Action::Accept, Action::Dismiss] {
        let [x, y, w, h] = a.bounds(s.width, s.height);
        assert!(s.hit(x + w / 2, y + h / 2) == Some(a));
    }
    Ok(())
}
