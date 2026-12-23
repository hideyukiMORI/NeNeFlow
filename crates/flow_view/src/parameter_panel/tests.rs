use super::*;
use crate::{Sheet, controls::Controls, modal::Modal};
use alloc::{boxed::Box, vec};
use flow_domain::{FlowNode, IoParameter, IoSet, IoSpecification, NodeKind, Process};
type Test<T = ()> = Result<T, &'static str>;

fn id(s: &str) -> Test<ElementId> {
    ElementId::parse(s).map_err(|_| "id")
}

fn fixture() -> Test<Process> {
    let kind = NodeKind::ManualTask;
    let bounds = kind.initial_bounds(220., 100.).map_err(|_| "bounds")?;
    let task = FlowNode::placed(id("task")?, kind, Some("確認"), bounds).map_err(|_| "task")?;
    Ok(Process::new(Some(id("p")?), None, vec![]).with_nodes(vec![task]))
}

fn apply_edit(p: &Process, edit: flow_domain::Edit<'_>) -> Test<Process> {
    use flow_domain::Edit;
    let index = p.document_ids().count();
    if let Edit::ChangeIoSet(target, change) = edit {
        let spec = p.task_io(target.task).ok_or("spec")?;
        let issue = matches!(change, flow_domain::IoSetChange::Parameter(_))
            || spec.needs_set_id(target.input, change);
        let issued = if issue {
            Some(id(&format!("set_item_{index}"))?)
        } else {
            None
        };
        p.changed_io_set(target, change, issued).map_err(|_| "set")
    } else if let Edit::AddProperty { task, name } = edit {
        p.added_property(task, id(&format!("property_{index}"))?, name)
            .map_err(|_| "property")
    } else if let Edit::AddParameter { task, input, name } = edit {
        p.added_parameter(task, id(&format!("item_{index}"))?, (input, name))
            .map_err(|_| "invalid")
    } else if let Edit::ChangeParameter { task, id, change } = edit {
        p.changed_parameter(task, id, change).map_err(|_| "change")
    } else {
        apply_link_edit(p, edit, index)
    }
}
fn apply_link_edit(p: &Process, edit: flow_domain::Edit<'_>, index: usize) -> Test<Process> {
    use flow_domain::Edit;
    if let Edit::ConnectData(c) = edit {
        p.connected_data(id(&format!("assoc_{index}"))?, c)
            .map_err(|_| "link")
    } else if let Edit::SetBends { id, bends } = edit {
        p.with_bends(id, bends).map_err(|_| "bends")
    } else if let Edit::ReconnectData { id, target } = edit {
        p.reconnected_data(id, target).map_err(|_| "target")
    } else if let Edit::RemoveDataLink(link) = edit {
        p.removed_data_link(link).map_err(|_| "remove")
    } else {
        Err("unknown edit")
    }
}

mod fields;
mod links;
mod properties;
mod sets;
fn open(p: Process) -> Test<Controls> {
    let process = core::cell::RefCell::new(p.clone());
    let mut e = Editor::new(
        Sheet::new(p, false, false),
        Box::new(move |_, request| {
            let crate::Drawing::Edit(edit) = request else {
                return Err("edit");
            };
            let mut p = process.borrow_mut();
            *p = apply_edit(&p, edit)?;
            Ok(Sheet::new(p.clone(), true, false))
        }),
    );
    assert!(!e.visible(Tool::Parameters));
    e.selected = Some(id("task")?);
    let mut s = Controls::initial();
    s.width = 700;
    s.height = 590;
    s.editor = Some(e);
    let previous = Action::Draw(Tool::Parameters);
    let [x, y, w, h] = previous.bounds(s.width, s.height);
    assert!(s.hit(x + w / 2, y + h / 2) == Some(previous));
    s.modal = Modal::parameter_list(s.editor.as_ref().ok_or("editor")?, previous);
    s.focus = s.panel().ok_or("panel")?.focus();
    Ok(s)
}

fn click(s: &mut Controls, a: Action) {
    let [x, y, w, h] = a.bounds(s.width, s.height);
    assert!(s.press(x + w / 2, y + h / 2));
    assert!(s.release(x + w / 2, y + h / 2) == Some(a));
    assert!(s.parameter_action(a));
}

fn add(s: &mut Controls, name: &str) -> Test {
    click(s, Action::Accept);
    assert!(s.focus == Action::Field);
    s.modal
        .as_mut()
        .and_then(|m| m.input.as_mut())
        .ok_or("field")?
        .set(name);
    click(s, Action::Accept);
    Ok(())
}

#[test]
fn pointer_keyboard_restore_direction_and_cancel() -> Test {
    let mut s = open(fixture()?)?;
    assert!(s.focus == Action::Accept);
    for name in ["申請", "申請", "   ", "控え"] {
        add(&mut s, name)?;
    }
    assert_eq!(s.cursor().ok_or("cursor")?.position(), "4 / 4");
    click(&mut s, Action::ListPage(false));
    assert_ne!(s.list_row(0), s.list_row(1));
    assert_eq!(s.list_row(2).ok_or("row")?.0, s.text().io_unnamed);
    click(&mut s, Action::ListRow(1));
    assert!(s.parameter_key(VK::RIGHT));
    add(&mut s, "承認")?;
    click(&mut s, Action::IoTab(true));
    check_cancel(s)
}

fn check_cancel(mut s: Controls) -> Test {
    assert_eq!(s.cursor().ok_or("cursor")?.position(), "2 / 4");
    assert!(s.parameter_key(VK::END));
    assert_eq!(s.list_row(0).ok_or("name")?.0, "控え");
    assert!(s.parameter_key(VK::INSERT));
    assert!(!s.parameter_key(VK::LEFT));
    click(&mut s, Action::Dismiss);
    assert_eq!(s.cursor().ok_or("cursor")?.position(), "4 / 4");
    click(&mut s, Action::Dismiss);
    assert!(s.modal.is_none() && s.focus == Action::Draw(Tool::Parameters));
    Ok(())
}

#[test]
fn multiple_sets_lock_only_one_direction() -> Test {
    let mut set = IoSet::new(None, None);
    set.members.push(id("i")?);
    let field = IoParameter {
        subject: None,
        id: id("i")?,
        name: None,
        collection: None,
        state: None,
    };
    let spec = IoSpecification::new(
        None,
        (vec![field], vec![set.clone(), set]),
        (vec![], vec![IoSet::new(None, None)]),
    )
    .ok_or("spec")?;
    let mut s = open(fixture()?.with_task_io([(id("task")?, spec)].into()))?;
    assert!(!s.enabled(Action::Accept));
    assert_eq!(
        s.panel().ok_or("panel")?.reason(),
        Some(s.text().io_multiple)
    );
    assert!(s.list_row(0).ok_or("set")?.1.contains("1, 2"));
    assert!(!s.parameter_action(Action::Accept));
    assert!(!s.parameter_key(VK::INSERT));
    assert!(s.parameter_key(VK::RIGHT));
    add(&mut s, "出力")?;
    assert!(s.parameter_key(VK::LEFT));
    assert!(!s.enabled(Action::Accept));
    Ok(())
}

#[test]
fn read_only_and_late_status_change_prevent_submission() -> Test {
    let mut s = open(fixture()?.into_review_only())?;
    assert!(!s.enabled(Action::Accept));
    assert!(!s.parameter_action(Action::Accept));
    let mut s = open(fixture()?)?;
    click(&mut s, Action::Accept);
    s.editor.as_mut().ok_or("editor")?.sheet.status = crate::FileStatus::Saving;
    click(&mut s, Action::Accept);
    assert!(s.focus == Action::Field);
    assert!(
        s.editor
            .as_ref()
            .ok_or("editor")?
            .sheet
            .process
            .task_io(&id("task")?)
            .is_none()
    );
    Ok(())
}

#[test]
fn linked_task_shows_count_and_accepts_more_parameters() -> Test {
    let task = id("task")?;
    let slot = id("item")?;
    let data = id("storage")?;
    let p = fixture()?
        .added_parameter(&task, slot.clone(), (true, None))
        .map_err(|_| "add")?
        .placed_store(data.clone(), None, (32., 100.))
        .map_err(|_| "place")?;
    let connection = flow_domain::DataConnection {
        task: &task,
        slot: &slot,
        data: &data,
        input: true,
    };
    let linked = p
        .connected_data(id("load")?, connection)
        .map_err(|_| "connect")?;
    let mut s = open(linked)?;
    assert!(
        s.list_row(0)
            .ok_or("row")?
            .1
            .contains(&format!("{} 1", s.text().io_links))
    );
    assert!(s.enabled(Action::Accept));
    add(&mut s, "追記")?;
    assert_eq!(s.cursor().ok_or("list")?.len(), 2);
    Ok(())
}

#[test]
fn small_and_large_dialog_hit_targets_match_actions() -> Test {
    let mut s = open(fixture()?)?;
    add(&mut s, "入力")?;
    for (width, height) in [
        (680, 420),
        (700, 590),
        (960, 640),
        (1180, 720),
        (1920, 1080),
    ] {
        s.width = width;
        s.height = height;
        for &a in s.actions() {
            let [x, y, w, h] = a.bounds(width, height);
            assert!(x >= 0 && y >= 0 && x + w <= width && y + h <= height);
            assert!(s.hit(x + w / 2, y + h / 2) == Some(a));
        }
        assert!(!s.enabled(Action::Draw(Tool::Canvas)));
    }
    Ok(())
}

#[test]
fn accessible_tabs_and_rows_in_all_languages() -> Test {
    let mut s = open(fixture()?)?;
    add(&mut s, "申請")?;
    for lang in crate::Language::ALL {
        s.editor.as_mut().ok_or("editor")?.set_language(lang);
        let tree = crate::accessible::tree_at_scale(&s, 1.5);
        for a in [
            Action::IoTab(true),
            Action::IoTab(false),
            Action::ListRow(0),
        ] {
            let node = &tree
                .nodes
                .iter()
                .find(|(i, _)| *i == a.node_id())
                .ok_or("node")?
                .1;
            let label = node.label().ok_or("label")?;
            assert_eq!(node.role(), accesskit::Role::RadioButton);
            if let Action::IoTab(input) = a {
                assert!(label.contains(if input {
                    lang.text().io_input
                } else {
                    lang.text().io_output
                }));
            } else {
                assert!(label.contains("申請") && label.contains("item_"));
            }
        }
    }
    Ok(())
}
