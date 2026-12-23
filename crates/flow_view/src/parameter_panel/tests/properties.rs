use super::*;

#[test]
fn property_selection_survives_direction_and_mode_changes() -> Test {
    let mut s = open(fixture()?)?;
    click(&mut s, Action::Properties);
    for name in ["A", "A", "", "D"] {
        add(&mut s, name)?;
    }
    assert!(!s.parameter_key(VK::CHAR_S));
    assert!(s.parameter_key(VK::RIGHT));
    assert_eq!(s.cursor().ok_or("last")?.position(), "4 / 4");
    assert!(s.parameter_key(VK::CHAR_P));
    add(&mut s, "出力")?;
    click(&mut s, Action::Properties);
    assert_eq!(s.list_row(0).ok_or("row")?.0, "D");
    click(&mut s, Action::IoDetails);
    assert!(!s.enabled(Action::ListRow(2)));
    add(&mut s, "変更")?;
    click(&mut s, Action::IoDetails);
    click(&mut s, Action::ListRow(1));
    add(&mut s, "保留")?;
    check_fields(s)
}

fn check_fields(mut s: Controls) -> Test {
    click(&mut s, Action::IoDetails);
    assert_eq!(s.list_row(0).ok_or("name")?.1, "変更");
    assert_eq!(s.list_row(1).ok_or("state")?.1, "保留");
    click(&mut s, Action::IoDelete);
    assert!(s.focus == Action::Dismiss);
    click(&mut s, Action::Accept);
    assert_eq!(s.cursor().ok_or("rest")?.position(), "3 / 3");
    click(&mut s, Action::Properties);
    assert_eq!(s.list_row(0).ok_or("io")?.0, "出力");
    Ok(())
}

#[test]
fn opposite_links_on_same_data_are_independent() -> Test {
    let p = fixture()?
        .placed_store(id("data")?, Some("台帳"), (500., 100.))
        .map_err(|_| "data")?;
    let mut s = open(p)?;
    click(&mut s, Action::Properties);
    add(&mut s, "共用")?;
    for input in [true, false] {
        click(&mut s, Action::IoTab(input));
        click(&mut s, Action::IoLinks);
        assert!(s.panel().ok_or("panel")?.left());
        click(&mut s, Action::Accept);
    }
    let label = s.list_row(0).ok_or("row")?.1;
    assert!(label.contains("入力 1") && label.contains("出力 1"));
    click(&mut s, Action::IoLinks);
    assert_eq!(s.cursor().ok_or("one")?.len(), 1);
    click(&mut s, Action::Accept);
    click(&mut s, Action::Accept);
    let label = s.list_row(0).ok_or("row")?.1;
    assert!(label.contains("入力 1") && label.contains("出力 0"));
    click(&mut s, Action::IoDetails);
    assert!(!s.enabled(Action::IoDelete));
    let e = s.editor.as_ref().ok_or("editor")?;
    assert!(e.sheet.process.task_io(&id("task")?).is_none());
    assert!(e.sheet.process.data_links()[0].input);
    Ok(())
}

#[test]
fn protected_properties_reject_add_and_edit() -> Test {
    let p = fixture()?
        .added_property(&id("task")?, id("key")?, None)
        .map_err(|_| "property")?;
    let mut s = open(p.into_review_only())?;
    click(&mut s, Action::Properties);
    assert!(!s.enabled(Action::Accept));
    click(&mut s, Action::IoDetails);
    assert!(!s.enabled(Action::IoDelete));
    assert!(!s.enabled(Action::Accept));
    Ok(())
}

#[test]
fn mixed_reconnect_candidates_keep_kind_direction_and_owner() -> Test {
    let task = &id("task")?;
    let p = super::links::duplicates()?
        .added_property(task, id("proof")?, Some("受領"))
        .map_err(|_| "create")?;
    let mut s = open(p)?;
    click(&mut s, Action::ListRow(1));
    click(&mut s, Action::IoLinks);
    click(&mut s, Action::IoLocate);
    let e = s.editor.as_ref().ok_or("editor")?;
    let old = e.data_link().ok_or("old")?.clone();
    s.modal = Modal::parameter_list(e, Action::Draw(Tool::Parameters));
    click(&mut s, Action::IoTab(false));
    assert_eq!(s.cursor().ok_or("items")?.len(), 2);
    let row = s.list_row(1).ok_or("property")?;
    assert!(row.1.contains("proof") && row.1.contains(s.text().io_properties));
    click(&mut s, Action::ListRow(1));
    click(&mut s, Action::Accept);
    click(&mut s, Action::Accept);
    let e = s.editor.as_ref().ok_or("edit")?;
    let changed = e.data_link().ok_or("changed")?;
    assert_eq!(changed.slot.as_ref(), Some(&id("proof")?));
    assert_eq!(old.layout, changed.layout);
    assert_eq!(old.id, changed.id);
    Ok(())
}
