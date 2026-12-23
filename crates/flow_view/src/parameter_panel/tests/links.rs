use super::*;

fn example() -> Test<Process> {
    let task = id("task")?;
    let p = fixture()?
        .added_parameter(&task, id("skip")?, (true, None))
        .map_err(|_| "item")?
        .added_parameter(&task, id("a")?, (true, Some("受領")))
        .map_err(|_| "slot")?
        .added_parameter(&task, id("b")?, (false, Some("記録")))
        .map_err(|_| "out")?;
    p.placed_store(id("left")?, Some("台帳"), (20., 70.))
        .map_err(|_| "left")?
        .placed_store(id("right")?, Some("台帳"), (500., 100.))
        .map_err(|_| "right")
}

fn select_input(p: Process) -> Test<Controls> {
    let mut s = open(p)?;
    click(&mut s, Action::ListRow(1));
    click(&mut s, Action::IoLinks);
    Ok(s)
}

fn links(s: &Controls) -> Test<&[flow_domain::DataLink]> {
    Ok(s.editor
        .as_ref()
        .ok_or("editor")?
        .sheet
        .process
        .data_links())
}

#[test]
fn same_name_and_direction_survive_navigation() -> Test {
    let mut s = select_input(example()?)?;
    let a = s.list_row(0).ok_or("0")?;
    let b = s.list_row(1).ok_or("1")?;
    assert_eq!(a.0, b.0);
    assert_ne!(a.1, b.1);
    assert!(a.1.contains("left") && a.1.contains("(20, 70)"));
    assert!(
        s.panel()
            .ok_or("panel")?
            .hint(s.text())
            .contains("left  →  task / a")
    );
    assert!(!s.parameter_key(VK::DELETE));
    click(&mut s, Action::Accept);
    check_input(&mut s)?;
    check_output(s)
}

fn check_input(s: &mut Controls) -> Test {
    assert_eq!(s.cursor().ok_or("cursor")?.position(), "2 / 2");
    assert_eq!(links(s)?[0].slot.as_ref(), Some(&id("a")?));
    assert!(links(s)?[0].input);
    assert!(s.parameter_key(VK::CHAR_L));
    assert!(!s.panel().ok_or("panel")?.left());
    assert!(s.parameter_key(VK::LEFT));
    assert_eq!(s.cursor().ok_or("cursor")?.position(), "1 / 1");
    assert!(s.list_row(0).ok_or("row")?.1.contains("right"));
    click(s, Action::Dismiss);
    Ok(())
}

fn check_output(mut s: Controls) -> Test {
    assert!(s.parameter_key(VK::RIGHT));
    click(&mut s, Action::IoLinks);
    click(&mut s, Action::ListRow(1));
    assert!(
        s.panel()
            .ok_or("out")?
            .hint(s.text())
            .contains("task / b  →  right")
    );
    click(&mut s, Action::Accept);
    let [a, b] = links(&s)? else {
        return Err("two");
    };
    assert!(a.input && !b.input);
    assert_eq!(b.data, id("right")?);
    assert!(!s.panel().ok_or("param")?.input);
    Ok(())
}

pub(super) fn duplicates() -> Test<Process> {
    let c = flow_domain::DataConnection {
        task: &id("task")?,
        slot: &id("a")?,
        data: &id("left")?,
        input: true,
    };
    example()?
        .connected_data(id("one")?, c)
        .map_err(|_| "one")?
        .connected_data(id("two")?, c)
        .map_err(|_| "two")
}

#[test]
fn only_confirmed_link_is_removed() -> Test {
    let mut s = select_input(duplicates()?)?;
    assert_eq!(s.cursor().ok_or("count")?.position(), "1 / 2");
    assert!(s.list_row(1).ok_or("second")?.1.contains("two"));
    click(&mut s, Action::ListRow(1));
    assert!(s.parameter_key(VK::DELETE));
    assert!(s.focus == Action::Dismiss && !s.enabled(Action::ListRow(0)));
    assert!(s.modal.as_ref().ok_or("confirm")?.message.contains("two"));
    assert!(!s.parameter_key(VK::LEFT));
    click(&mut s, Action::Dismiss);
    check_second_confirmation(s)
}

fn check_second_confirmation(mut s: Controls) -> Test {
    assert_eq!(links(&s)?.len(), 2);
    assert_eq!(s.cursor().ok_or("selection")?.position(), "2 / 2");
    click(&mut s, Action::Accept);
    click(&mut s, Action::Accept);
    assert_eq!(links(&s)?.len(), 1);
    assert_eq!(links(&s)?[0].id, id("one")?);
    assert!(s.focus == Action::ListRow(1));
    Ok(())
}

#[test]
fn review_only_and_invalid_placement_protect_both_sides() -> Test {
    let mut s = select_input(duplicates()?.into_review_only())?;
    assert!(!s.enabled(Action::Accept));
    assert!(!s.parameter_key(VK::DELETE));
    click(&mut s, Action::IoTab(true));
    assert!(!s.enabled(Action::Accept));
    let overlap = example()?
        .moved(&id("left")?, 220., 100.)
        .map_err(|_| "move")?;
    let mut s = select_input(overlap)?;
    assert!(!s.enabled(Action::Accept));
    assert!(s.parameter_key(VK::DOWN));
    assert!(s.enabled(Action::Accept));
    s.editor.as_mut().ok_or("editor")?.sheet.status = crate::FileStatus::Saving;
    click(&mut s, Action::Accept);
    assert!(links(&s)?.is_empty());
    assert!(!s.enabled(Action::Accept));
    Ok(())
}

fn located() -> Test<Controls> {
    let mut s = select_input(duplicates()?)?;
    click(&mut s, Action::IoLocate);
    assert!(s.modal.is_none() && s.focus == Action::Draw(Tool::Canvas));
    let e = s.editor.as_ref().ok_or("editor")?;
    assert_eq!(e.selected, Some(id("one")?));
    assert_eq!(e.hit(e.cursor), e.selected);
    assert!(e.available(Tool::Parameters) && !e.available(Tool::Name));
    Ok(s)
}

#[test]
fn reconnect_only_selected_link_and_confirm_one_end_at_a_time() -> Test {
    let mut s = located()?;
    let before = links(&s)?.to_vec();
    let f7 = Action::Draw(Tool::Parameters);
    s.modal = Modal::parameter_list(s.editor.as_ref().ok_or("editor")?, f7);
    click(&mut s, Action::Accept);
    assert!(s.focus == Action::Dismiss);
    assert!(
        s.modal
            .as_ref()
            .ok_or("prompt")?
            .message
            .contains("left  →  right")
    );
    click(&mut s, Action::Dismiss);
    assert_eq!(links(&s)?, &before);
    click(&mut s, Action::Accept);
    click(&mut s, Action::Accept);
    assert_eq!(links(&s)?[0].data, id("right")?);
    change_slot(s, &before[1])
}

fn change_slot(mut s: Controls, unchanged: &flow_domain::DataLink) -> Test {
    assert!(s.parameter_key(VK::RIGHT));
    assert!(!s.parameter_key(VK::DELETE));
    click(&mut s, Action::Accept);
    assert!(
        s.modal
            .as_ref()
            .ok_or("prompt")?
            .message
            .contains("a  →  skip")
    );
    click(&mut s, Action::Accept);
    click(&mut s, Action::Dismiss);
    assert!(s.modal.is_none());
    assert_eq!(links(&s)?[0].slot, Some(id("skip")?));
    assert_eq!(&links(&s)?[1], unchanged);
    Ok(())
}

#[test]
fn selected_duplicate_drag_preview_bend_keys_and_cycle() -> Test {
    let mut s = located()?;
    let e = s.editor.as_mut().ok_or("editor")?;
    let start = e.cursor;
    let point = (start.0, start.1 - 53);
    e.press(start);
    e.motion(point);
    let preview = e.route_preview(&id("one")?).ok_or("preview")?.clone();
    assert!(!e.release(point));
    let link = e.data_link().ok_or("link")?;
    assert_eq!(link.layout, preview);
    assert_eq!(preview.points().len(), 3);
    assert!(e.available(Tool::Straighten));
    e.press(point);
    assert!(!e.release((point.0 + 28, point.1)));
    let moved = e.data_link().ok_or("moved")?.layout.clone();
    assert_ne!(moved, preview);
    assert_eq!(moved.points().len(), 3);
    bend_keys(e, (s.width, s.height))
}
fn bend_keys(e: &mut Editor, size: (i32, i32)) -> Test {
    e.key(VK::INSERT, size);
    assert_eq!(e.bend_index(), 1);
    e.key(VK::END, size);
    assert_eq!(e.bend_index(), 0);
    e.key(VK::DELETE, size);
    assert_eq!(e.data_link().ok_or("deleted")?.layout.points().len(), 3);
    e.activate(Tool::Straighten, size, None);
    assert!(!e.available(Tool::Straighten));
    e.activate(Tool::Next, size, None);
    assert_eq!(e.selected, Some(id("two")?));
    Ok(())
}

#[test]
fn locate_shortcut_and_read_only_protection() -> Test {
    let mut s = select_input(duplicates()?.into_review_only())?;
    click(&mut s, Action::ListRow(1));
    assert!(s.parameter_key(VK::CHAR_G));
    let e = s.editor.as_mut().ok_or("editor")?;
    assert_eq!(e.selected, Some(id("two")?));
    assert!(!e.available(Tool::Parameters));
    let start = e.cursor;
    e.press(start);
    assert!(!e.release((start.0, start.1 - 80)));
    assert_eq!(e.data_link().ok_or("locked")?.layout.points().len(), 2);
    Ok(())
}
