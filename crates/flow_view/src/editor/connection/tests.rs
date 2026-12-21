use super::{Drawing, Edit, Editor, ElementId, FlowNode, Tool};
use crate::Sheet;
use alloc::boxed::Box;
use flow_domain::{NodeKind, Process};

type TestResult<T = ()> = Result<T, &'static str>;

fn node(id: &str, kind: NodeKind, x: f64) -> TestResult<FlowNode> {
    let area = kind.initial_bounds(x, 50.).map_err(|_| "bounds")?;
    Ok(FlowNode::new(ElementId::parse(id).map_err(|_| "id")?, kind, None).with_bounds(area))
}

fn editor() -> TestResult<Editor> {
    let process = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![
        node("start", NodeKind::Start, 0.)?,
        node("task", NodeKind::Task, 120.)?,
        node("end", NodeKind::End, 350.)?,
    ]);
    let sheet = Sheet::new(process.clone(), false, false);
    Ok(Editor::new(
        sheet,
        Box::new(move |_, request| {
            let Drawing::Edit(Edit::Connect { from, to }) = request else {
                return Err("unexpected edit");
            };
            let id = ElementId::parse("flow").map_err(|_| "id")?;
            let next = process
                .with_connection(id, from, to)
                .map_err(|_| "invalid")?;
            Ok(Sheet::new(next, true, false))
        }),
    ))
}

const START: (i32, i32) = (162, 156);
const TASK: (i32, i32) = (333, 176);
const END: (i32, i32) = (512, 156);
const EMPTY: (i32, i32) = (433, 300);

#[test]
fn localized_feedback_distinguishes_snapping_from_free_placement() -> TestResult {
    let mut e = editor()?;
    e.tool = Tool::Place(NodeKind::Task);
    for lang in crate::Language::ALL {
        e.set_language(lang);
        e.view.grid = crate::Grid::INITIAL;
        e.free_move = false;
        assert_eq!(e.hint(), lang.text().place);
        e.view.grid = e.view.grid.toggled();
        let snapped = e.hint();
        assert!(
            snapped.contains("Shift") && snapped.contains("Esc"),
            "{lang:?}"
        );
        e.free_move = true;
        assert_ne!(e.hint(), snapped);
        assert!(e.hint().contains("Shift") && e.description().contains(e.hint()));
    }
    Ok(())
}

#[test]
fn localized_feedback_tracks_connection_and_read_only_selection() -> TestResult {
    let mut e = editor()?;
    e.set_language(crate::Language::En);
    e.tool = Tool::Connect;
    e.press(TASK);
    e.motion(START);
    assert_eq!(e.hint(), "Cannot connect these shapes · Esc to cancel");
    e.motion(END);
    assert!(e.hint().contains("Release"));
    assert!(!e.release(EMPTY));
    assert_eq!(e.hint(), "Connection canceled");
    assert!(e.sheet.process.flows().is_empty());
    e.cancel();
    e.sheet.process = e.sheet.process.clone().into_review_only();
    assert!(e.label(Tool::Canvas).contains("Read-only"));
    assert!(e.description().contains("Read-only"));
    assert_eq!(e.label(Tool::Select), "Select");
    Ok(())
}

#[test]
fn preview_matches_the_only_committed_route() -> TestResult {
    let mut e = editor()?;
    e.tool = Tool::Connect;
    e.press(START);
    e.motion(TASK);
    let from = e.connection_source().ok_or("source")?;
    let to = e.connection_target().ok_or("target")?.id();
    let preview = e
        .sheet
        .process
        .connection_layout(from, to)
        .map_err(|_| "route")?;
    assert!(e.sheet.process.flows().is_empty());
    assert!(!e.release(TASK));
    assert!(e.connection_source().is_none());
    assert_eq!(e.sheet.process.flows().len(), 1);
    assert_eq!(
        e.flow().and_then(flow_domain::SequenceFlow::layout),
        Some(&preview)
    );
    Ok(())
}

#[test]
fn message_event_end_handles_allow_only_messages() -> TestResult {
    let n = node("end", NodeKind::MessageEnd, 0.)?;
    let pool = node("pool", NodeKind::Pool, 120.)?;
    let task = node("task", NodeKind::Task, 500.)?;
    let p = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![
        n.clone(),
        pool.clone(),
        task.clone()
    ]);
    let mut e = Editor::new(
        Sheet::new(p.clone(), false, false),
        Box::new(move |_, request| {
            let Drawing::Edit(Edit::Connect { from, to }) = request else {
                return Err("unexpected edit");
            };
            let id = ElementId::parse("msg").map_err(|_| "id")?;
            let changed = p.with_connection(id, from, to).map_err(|_| "invalid")?;
            Ok(Sheet::new(changed, true, false))
        }),
    );
    e.selected = Some(n.id().clone());
    assert!(e.connection_handles().is_some());
    e.connect_nodes(n.id(), task.id());
    assert!(e.sheet.process.flows().is_empty());
    e.connect_nodes(n.id(), pool.id());
    assert!(e.flow().is_some_and(flow_domain::SequenceFlow::is_message));
    Ok(())
}

#[test]
fn handles_track_zoom_and_leave_the_shape_body_free() -> TestResult {
    let mut e = editor()?;
    e.pick(e.hit(START));
    e.view.zoom_at(50, START);
    let right = (START.0 + 27, START.1);
    assert!(e.handle_at(START).is_none());
    assert_eq!(e.handle_at(right), e.selected);
    e.press(right);
    assert!(!e.release((right.0 + 2, right.1)));
    e.press(right);
    assert!(!e.release((420, 186)));
    assert!(e.flow().is_some());
    e.pick(e.hit(START));
    e.view.zoom_at(-120, START);
    assert!(e.connection_handles().is_none());
    Ok(())
}

#[test]
fn invalid_sources_and_targets_never_commit() -> TestResult {
    let mut e = editor()?;
    e.tool = Tool::Connect;
    for (a, b) in [(END, TASK), (TASK, START)] {
        e.press(a);
        e.motion(b);
        assert!(e.hint().contains("接続できません"));
        assert!(!e.release(b));
        assert_eq!(e.notice, "invalid");
        assert!(e.sheet.process.flows().is_empty());
    }
    Ok(())
}

#[test]
fn returning_to_the_source_or_cancelling_does_not_arm_a_click() -> TestResult {
    let mut e = editor()?;
    e.tool = Tool::Connect;
    for (a, b) in [(TASK, TASK), (TASK, EMPTY), (EMPTY, END)] {
        e.press(a);
        e.motion(START);
        assert!(!e.release(b));
        assert!(e.connection_source().is_none());
    }
    e.press(TASK);
    e.motion(END);
    e.cancel();
    assert!(!e.release(END));
    assert!(e.sheet.process.flows().is_empty());
    Ok(())
}

#[test]
fn two_clicks_still_allow_an_explicit_self_loop() -> TestResult {
    let mut e = editor()?;
    e.tool = Tool::Connect;
    for _ in 0..2 {
        e.press(TASK);
        assert!(e.release((TASK.0 + 3, TASK.1)));
        e.pick(e.hit(e.cursor));
    }
    assert_eq!(e.sheet.process.flows().len(), 1);
    Ok(())
}
