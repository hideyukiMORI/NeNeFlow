use super::{Drawing, Edit, Editor, Tool};
use crate::{Sheet, action::Action, controls::Controls};
use alloc::boxed::Box;
use flow_domain::{ElementId, FlowNode, NodeKind, Process};

type Test<T = ()> = Result<T, &'static str>;

fn id(name: &str) -> Test<ElementId> {
    ElementId::parse(name).map_err(|_| "id")
}
fn state(size: (i32, i32)) -> Test<Controls> {
    let node = |key: &str, x: f64| -> Test<FlowNode> {
        let kind = NodeKind::Task;
        let area = kind.initial_bounds(x, 40.).map_err(|_| "bounds")?;
        FlowNode::placed(id(key)?, kind, Some(key), area).map_err(|_| "node")
    };
    let p = Process::new(Some(id("p")?), None, alloc::vec![])
        .with_nodes(alloc::vec![node("a", 0.)?, node("b", 600.)?])
        .with_connection(id("f")?, &id("a")?, &id("b")?)
        .map_err(|_| "flow")?;
    let sheet = Sheet::new(p.clone(), false, false);
    let current = core::cell::RefCell::new(p);
    let mut e = Editor::new(
        sheet,
        Box::new(move |_, request| {
            let mut p = current.borrow_mut();
            *p = if let Drawing::Edit(Edit::LinkFlow { flow, name }) = request {
                p.linked_flow(flow, name, (id("send")?, id("catch")?, id("tail")?))
            } else if let Drawing::Edit(Edit::JoinLink(link)) = request {
                p.joined_link(link)
            } else {
                return Err("unexpected");
            }
            .map_err(|_| "invalid")?;
            Ok(Sheet::new(p.clone(), true, false))
        }),
    );
    e.selected = Some(id("f")?);
    let mut s = Controls::initial();
    (s.width, s.height) = size;
    s.editor = Some(e);
    Ok(s)
}

fn click(s: &mut Controls, tool: Tool) {
    let action = Action::Draw(tool);
    let [x, y, w, h] = action.bounds(s.width, s.height);
    assert!(y + h <= s.height - 28);
    assert!(s.press(x + w / 2, y + h / 2));
    assert!(s.release(x + w / 2, y + h / 2) == Some(action));
}

#[test]
fn link_buttons_follow_the_selection_and_refuse_empty_names() -> Test {
    for size in [(680, 420), (800, 451), (960, 452), (1180, 720)] {
        check_controls(size)?;
    }
    Ok(())
}

fn check_controls(size: (i32, i32)) -> Test {
    let mut s = state(size)?;
    click(&mut s, Tool::LinkFlow);
    let e = s.drawing().ok_or("editor")?;
    let first = e.sheet.process.clone();
    e.activate(Tool::LinkFlow, size, Some(" "));
    assert_eq!(e.notice, e.text().pair_invalid);
    assert_eq!(e.sheet.process, first);
    e.activate(Tool::LinkFlow, size, Some("合流"));
    assert_eq!(e.selected, Some(id("send")?));
    assert_eq!(e.prompt(Tool::LinkName).ok_or("prompt")?.1, "合流");
    click(&mut s, Tool::LinkName);
    click(&mut s, Tool::VisitLink);
    click(&mut s, Tool::JoinLink);
    let e = s.drawing().ok_or("editor")?;
    e.activate(Tool::VisitLink, size, None);
    assert_eq!(e.selected, Some(id("catch")?));
    let pair = e.sheet.process.clone();
    assert!(e.confirm(Tool::JoinLink).ok_or("confirm")?.contains("合流"));
    e.cancel();
    assert_eq!(e.sheet.process, pair);
    e.activate(Tool::JoinLink, size, None);
    assert_eq!(e.selected, Some(id("f")?));
    assert_eq!(e.sheet.process, first);
    Ok(())
}
