use super::*;

fn with_output() -> Test<Controls> {
    let mut s = open(fixture()?)?;
    assert!(s.parameter_key(VK::RIGHT));
    add(&mut s, "A")?;
    add(&mut s, "A")?;
    assert!(s.parameter_key(VK::F2));
    Ok(s)
}

#[test]
fn attributes_keep_the_output_and_change_only_the_selected_item() -> Test {
    let mut s = with_output()?;
    assert!(!s.parameter_key(VK::INSERT));
    assert!(!s.parameter_key(VK::CHAR_L));
    assert_eq!(s.list_row(0).ok_or("name")?.1, "A");
    add(&mut s, "B")?;
    assert_eq!(s.list_row(0).ok_or("first")?.0, "A");
    assert_eq!(s.list_row(1).ok_or("second")?.0, "B");
    click(&mut s, Action::IoDetails);
    click(&mut s, Action::ListRow(1));
    add(&mut s, "確定")?;
    click(&mut s, Action::IoDetails);
    assert_eq!(s.list_row(1).ok_or("state")?.1, "確定");
    check_choice(s)
}
fn check_choice(mut s: Controls) -> Test {
    for value in [Some(true), Some(false), None] {
        assert!(s.parameter_key(VK::END));
        click(&mut s, Action::Accept);
        assert!(!s.parameter_key(VK::LEFT));
        let m = s.modal.as_mut().ok_or("prompt")?;
        assert!(m.choosing_boolean());
        m.choice = value;
        let label = s
            .modal
            .as_ref()
            .ok_or("choice")?
            .choice_label(value, s.text());
        click(&mut s, Action::Accept);
        assert!(!s.panel().ok_or("panel")?.input);
        assert_eq!(s.cursor().ok_or("selection")?.position(), "2 / 2");
        click(&mut s, Action::IoDetails);
        assert_eq!(s.list_row(2).ok_or("kind")?.1, label);
    }
    Ok(())
}

#[test]
fn cancel_and_confirm_removal_restore_selection() -> Test {
    let mut s = with_output()?;
    assert!(s.parameter_key(VK::DOWN));
    click(&mut s, Action::Accept);
    click(&mut s, Action::Dismiss);
    assert!(s.focus == Action::ListRow(1));
    assert!(s.parameter_key(VK::DELETE));
    assert!(s.focus == Action::Dismiss);
    assert!(!s.parameter_key(VK::DELETE));
    click(&mut s, Action::Dismiss);
    assert!(s.focus == Action::ListRow(1));
    click(&mut s, Action::IoDelete);
    click(&mut s, Action::Accept);
    assert_eq!(s.cursor().ok_or("one")?.position(), "1 / 1");
    click(&mut s, Action::IoDetails);
    click(&mut s, Action::IoDelete);
    click(&mut s, Action::Accept);
    assert!(!s.enabled(Action::IoDetails));
    assert!(s.focus == Action::Accept);
    Ok(())
}

#[test]
fn linked_and_saving_parameters_cannot_be_deleted() -> Test {
    let mut s = with_output()?;
    click(&mut s, Action::IoDelete);
    s.editor.as_mut().ok_or("editor")?.sheet.status = crate::FileStatus::Saving;
    click(&mut s, Action::Accept);
    assert!(!s.enabled(Action::IoDelete));
    click(&mut s, Action::Dismiss);
    assert_eq!(s.cursor().ok_or("two")?.len(), 2);
    let p = super::links::duplicates()?;
    let mut s = open(p.clone())?;
    click(&mut s, Action::ListRow(1));
    click(&mut s, Action::IoDetails);
    assert!(!s.enabled(Action::IoDelete));
    assert!(s.enabled(Action::Accept));
    let mut s = open(p.into_review_only())?;
    click(&mut s, Action::IoDetails);
    assert!(!s.enabled(Action::Accept));
    assert!(!s.enabled(Action::IoDelete));
    Ok(())
}

#[test]
fn untouched_blank_name_and_choice_labels_are_preserved() -> Test {
    let task = id("task")?;
    let p = fixture()?
        .added_parameter(&task, id("blank")?, (true, Some("  ")))
        .map_err(|_| "item")?;
    let mut s = open(p.clone())?;
    click(&mut s, Action::IoDetails);
    click(&mut s, Action::Accept);
    click(&mut s, Action::Accept);
    assert_eq!(s.editor.as_ref().ok_or("editor")?.sheet.process, p);
    click(&mut s, Action::IoDetails);
    click(&mut s, Action::ListRow(2));
    click(&mut s, Action::Accept);
    for lang in crate::Language::ALL {
        s.editor.as_mut().ok_or("editor")?.set_language(lang);
        let tree = crate::accessible::tree_at_scale(&s, 1.5);
        let t = lang.text();
        for (v, label) in [
            (None, t.unset),
            (Some(true), t.collection),
            (Some(false), t.single),
        ] {
            let id = Action::BooleanChoice(v).node_id();
            let node = &tree.nodes.iter().find(|(i, _)| *i == id).ok_or("choice")?.1;
            assert_eq!(node.label(), Some(label));
            assert_eq!(node.role(), accesskit::Role::RadioButton);
        }
    }
    Ok(())
}
