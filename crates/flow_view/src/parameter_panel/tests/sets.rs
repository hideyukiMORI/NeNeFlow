use super::*;
use crate::set_action::SetAction as B;

fn save_name(s: &mut Controls, name: &str) -> Test {
    assert!(s.focus == Action::Field);
    s.modal
        .as_mut()
        .and_then(|m| m.input.as_mut())
        .ok_or("field")?
        .set(name);
    click(s, Action::Accept);
    Ok(())
}

fn example() -> Test<Controls> {
    let mut s = open(fixture()?)?;
    assert!(!s.parameter_key(VK::CHAR_S));
    add(&mut s, "注文")?;
    assert!(s.parameter_key(VK::CHAR_S));
    assert!(!s.enabled(Action::Set(B::Delete)));
    click(&mut s, Action::Set(B::Rename));
    save_name(&mut s, "通常")?;
    assert!(s.parameter_key(VK::INSERT));
    save_name(&mut s, "代替")?;
    assert!(s.list_row(1).ok_or("group")?.0.contains("#2"));
    Ok(s)
}
fn spec(s: &Controls) -> Test<&IoSpecification> {
    s.editor
        .as_ref()
        .ok_or("editor")?
        .sheet
        .process
        .task_io(&id("task")?)
        .ok_or("spec")
}
#[test]
fn member_and_both_flags_are_local_to_selected_group() -> Test {
    let mut s = example()?;
    click(&mut s, Action::Accept);
    assert!(!s.enabled(Action::Set(B::Optional)));
    click(&mut s, Action::Accept);
    assert!(s.parameter_key(VK::CHAR_O));
    click(&mut s, Action::Set(B::During));
    let sets = spec(&s)?.input_sets();
    assert_eq!(sets[1].optional, sets[0].members);
    assert_eq!(sets[1].while_executing, sets[0].members);
    assert!(sets[0].optional.is_empty());
    remove_flags(&mut s)?;
    add_item_to_second_group(s)
}
fn remove_flags(s: &mut Controls) -> Test {
    assert!(s.parameter_key(VK::CHAR_W));
    click(s, Action::Set(B::Optional));
    let chosen = &spec(s)?.input_sets()[1];
    assert!(chosen.optional.is_empty());
    assert!(chosen.while_executing.is_empty());
    click(s, Action::Accept);
    assert!(spec(s)?.input_sets()[1].members.is_empty());
    Ok(())
}
fn add_item_to_second_group(mut s: Controls) -> Test {
    click(&mut s, Action::Set(B::Parameter));
    save_name(&mut s, "注文")?;
    let io = spec(&s)?;
    assert_eq!(io.inputs().len(), 2);
    assert_eq!(io.input_sets()[1].members[0], io.inputs()[1].id);
    assert!(!s.enabled(Action::Accept));
    click(&mut s, Action::Dismiss);
    assert!(!s.enabled(Action::Set(B::Delete)));
    click(&mut s, Action::Dismiss);
    assert_eq!(s.cursor().ok_or("position")?.position(), "1 / 2");
    assert!(!s.enabled(Action::Accept));
    Ok(())
}

#[test]
fn counterpart_is_directional_and_group_removal_requires_confirmation() -> Test {
    let mut s = example()?;
    click(&mut s, Action::Accept);
    assert!(s.parameter_key(VK::RIGHT));
    click(&mut s, Action::Accept);
    let io = spec(&s)?;
    assert_eq!(
        io.input_sets()[1].counterparts[0],
        *io.output_sets()[0].id.as_ref().ok_or("id")?
    );
    assert!(io.output_sets()[0].counterparts.is_empty());
    click(&mut s, Action::Dismiss);
    assert!(!s.parameter_key(VK::DELETE));
    click(&mut s, Action::Accept);
    click(&mut s, Action::IoTab(false));
    click(&mut s, Action::Accept);
    click(&mut s, Action::Dismiss);
    confirm_set_removal(s)
}
fn confirm_set_removal(mut s: Controls) -> Test {
    assert!(s.parameter_key(VK::DELETE));
    assert!(s.focus == Action::Dismiss);
    assert!(!s.parameter_key(VK::DOWN));
    click(&mut s, Action::Dismiss);
    assert_eq!(s.cursor().ok_or("position")?.position(), "2 / 2");
    click(&mut s, Action::Set(B::Delete));
    click(&mut s, Action::Accept);
    assert_eq!(spec(&s)?.input_sets().len(), 1);
    assert_eq!(spec(&s)?.input_sets()[0].name.as_deref(), Some("通常"));
    Ok(())
}
#[test]
fn empty_output_read_only_and_late_changes_are_safe() -> Test {
    let mut s = example()?;
    let p = s.editor.as_ref().ok_or("editor")?.sheet.process.clone();
    assert!(s.parameter_key(VK::RIGHT));
    click(&mut s, Action::Accept);
    assert!(s.focus == Action::Set(B::Parameter));
    assert!(s.parameter_key(VK::INSERT));
    save_name(&mut s, "結果")?;
    assert_eq!(spec(&s)?.outputs().len(), 1);
    click(&mut s, Action::Dismiss);
    assert!(s.parameter_key(VK::F2));
    s.editor.as_mut().ok_or("editor")?.sheet.status = crate::FileStatus::Saving;
    save_name(&mut s, "無効")?;
    assert!(spec(&s)?.output_sets()[0].name.is_none());
    let mut s = open(p.into_review_only())?;
    click(&mut s, Action::Set(B::Sets));
    assert!(!s.parameter_key(VK::INSERT));
    click(&mut s, Action::IoTab(false));
    click(&mut s, Action::Accept);
    assert!(s.focus == Action::Dismiss);
    assert!(!s.enabled(Action::Set(B::Parameter)));
    Ok(())
}
#[test]
fn group_actions_have_distinct_bounds_and_accessible_names() -> Test {
    let mut s = example()?;
    check_targets(&mut s)?;
    click(&mut s, Action::Accept);
    check_targets(&mut s)?;
    click(&mut s, Action::IoTab(false));
    check_targets(&mut s)
}
fn check_targets(s: &mut Controls) -> Test {
    for lang in crate::Language::ALL {
        s.editor.as_mut().ok_or("editor")?.set_language(lang);
        let tree = crate::accessible::tree_at_scale(s, 1.5);
        for &a in s.actions() {
            let [x, y, w, h] = a.bounds(s.width, s.height);
            assert!(s.hit(x + w / 2, y + h / 2) == Some(a));
            if s.enabled(a) {
                let node = &tree
                    .nodes
                    .iter()
                    .find(|(i, _)| *i == a.node_id())
                    .ok_or("node")?
                    .1;
                assert!(node.label().is_some_and(|l| !l.is_empty()));
            }
        }
    }
    Ok(())
}

#[test]
fn changed_spec_does_not_redirect_a_pending_rename() -> Test {
    let mut s = example()?;
    assert!(s.parameter_key(VK::F2));
    let e = s.editor.as_mut().ok_or("editor")?;
    let newer = e
        .sheet
        .process
        .changed_io_set(
            flow_domain::IoSetTarget {
                task: &id("task")?,
                input: true,
                index: 1,
            },
            flow_domain::IoSetChange::Rename(Some("更新済")),
            None,
        )
        .map_err(|_| "rename")?;
    e.sheet.process = newer;
    save_name(&mut s, "古い表示から確定")?;
    assert_eq!(spec(&s)?.input_sets()[1].name.as_deref(), Some("更新済"));
    assert!(!s.enabled(Action::Set(B::Rename)));
    Ok(())
}
