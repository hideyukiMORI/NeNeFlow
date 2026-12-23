use super::{EditRejection, EditSession, ElementId};
use flow_domain::{Edit, IoSetChange as Change, IoSetTarget, IoSpecification};

fn key(s: &str) -> Result<ElementId, EditRejection> {
    ElementId::parse(s).map_err(EditRejection::InvalidId)
}
fn spec(s: &EditSession) -> Result<&IoSpecification, EditRejection> {
    s.process()
        .task_io(&key("Task_1")?)
        .ok_or(EditRejection::ReadOnly)
}
fn example() -> Result<EditSession, EditRejection> {
    let first = key("Task_1")?;
    let s = EditSession::blank()?
        .place_task("検査", 60., 80.)?
        .place_task("別", 500., 80.)?;
    s.apply(Edit::AddParameter {
        task: &first,
        input: true,
        name: Some("注文"),
    })?
    .apply(Edit::AddParameter {
        task: &first,
        input: false,
        name: Some("結果"),
    })?
    .apply(Edit::AddParameter {
        task: &key("Task_2")?,
        input: true,
        name: None,
    })
}
fn apply(
    s: &EditSession,
    input: bool,
    index: usize,
    change: Change<'_>,
) -> Result<EditSession, EditRejection> {
    s.apply(Edit::ChangeIoSet(
        IoSetTarget {
            task: &key("Task_1")?,
            input,
            index,
        },
        change,
    ))
}
#[test]
fn memberships_remain_local_and_ordered() -> Result<(), EditRejection> {
    let base = example()?;
    let one = apply(&base, true, 0, Change::Add(Some("代替")))?;
    let two = apply(&one, true, 1, Change::Parameter(Some("添付")))?;
    let a = key("Parameter_1")?;
    let b = key("Parameter_4")?;
    let both = apply(&two, true, 1, Change::Member(&a, true))?;
    let optional = apply(&both, true, 1, Change::Optional(&a, true))?;
    let all = apply(&optional, true, 1, Change::WhileExecuting(&a, true))?;
    let input = spec(&all)?.input_sets();
    assert_eq!(input[1].members, [b.clone(), a.clone()]);
    assert_eq!(input[1].optional, alloc::vec![a.clone()]);
    assert_eq!(input[1].while_executing, input[1].optional);
    assert_eq!(input[0].members, alloc::vec![a.clone()]);
    let less = apply(&all, true, 1, Change::Member(&a, false))?;
    assert_eq!(less.process(), two.process());
    let back = less.undo().ok_or(EditRejection::ReadOnly)?;
    assert_eq!(back.process(), all.process());
    let same = apply(&back, true, 1, Change::Optional(&a, true))?;
    assert_eq!(
        same.redo().as_ref().map(EditSession::process),
        Some(less.process())
    );
    Ok(())
}

#[test]
fn anonymous_target_is_numbered_only_on_reference() -> Result<(), EditRejection> {
    let one = apply(&example()?, false, 0, Change::Add(None))?;
    let s = EditSession::resume(one.process().clone()).ok_or(EditRejection::ReadOnly)?;
    let linked = apply(&s, false, 1, Change::Counterpart(0, true))?;
    let first = key("IoSet_1")?;
    let second = key("IoSet_2")?;
    let spec1 = spec(&linked)?;
    assert_eq!(spec1.output_sets()[1].id.as_ref(), Some(&first));
    assert_eq!(spec1.input_sets()[0].id.as_ref(), Some(&second));
    assert!(spec1.input_sets()[0].counterparts.is_empty());
    assert_eq!(
        spec1.output_sets()[1].counterparts,
        alloc::vec![second.clone()]
    );
    assert!(apply(&linked, false, 1, Change::Remove).is_err());
    let mutual = apply(&linked, true, 0, Change::Counterpart(1, true))?;
    let reverse = apply(&mutual, false, 1, Change::Counterpart(0, false))?;
    assert!(apply(&reverse, false, 1, Change::Remove).is_err());
    let clear = apply(&reverse, true, 0, Change::Counterpart(1, false))?;
    assert_eq!(spec(&clear)?.input_sets()[0].id.as_ref(), Some(&second));
    check_set_removal(&clear)
}

fn check_set_removal(clear: &EditSession) -> Result<(), EditRejection> {
    let named = apply(clear, false, 1, Change::Rename(Some("副")))?;
    assert_eq!(spec(&named)?.output_sets()[1].name.as_deref(), Some("副"));
    let deleted = apply(&named, false, 1, Change::Remove)?;
    assert_eq!(spec(&deleted)?.output_sets().len(), 1);
    let undo = deleted.undo().ok_or(EditRejection::ReadOnly)?;
    assert_eq!(undo.process(), named.process());
    Ok(())
}

#[test]
fn reject_wrong_direction_missing_owner_and_last_membership() -> Result<(), EditRejection> {
    let initial = example()?;
    let id = key("Parameter_1")?;
    assert!(apply(&initial, true, 0, Change::Remove).is_err());
    let s = apply(&initial, true, 0, Change::Add(None))?;
    assert!(apply(&s, true, 0, Change::Remove).is_err());
    assert!(apply(&s, true, 0, Change::Member(&id, false)).is_err());
    assert!(apply(&s, true, 1, Change::Optional(&id, true)).is_err());
    assert!(apply(&s, true, 1, Change::WhileExecuting(&id, true)).is_err());
    assert!(apply(&s, true, 1, Change::Counterpart(1, true)).is_err());
    assert!(apply(&s, true, 2, Change::Rename(None)).is_err());
    check_scope(&s)
}
fn check_scope(s: &EditSession) -> Result<(), EditRejection> {
    for wrong in [key("Parameter_2")?, key("Parameter_3")?, key("missing")?] {
        assert!(apply(s, true, 1, Change::Member(&wrong, true)).is_err());
        assert!(apply(s, true, 0, Change::Optional(&wrong, false)).is_err());
    }
    let task = &key("Task_1")?;
    let target = IoSetTarget {
        task,
        input: true,
        index: 0,
    };
    assert!(
        s.apply(Edit::AddParameter {
            task,
            input: true,
            name: None
        })
        .is_err()
    );
    assert!(
        s.process()
            .changed_io_set(target, Change::Add(None), Some(task.clone()))
            .is_err()
    );
    let read = EditSession::inspect(s.process().clone());
    assert_eq!(
        apply(&read, true, 1, Change::Remove),
        Err(EditRejection::ReadOnly)
    );
    let p = s.process().clone().into_review_only();
    assert!(
        p.changed_io_set(target, Change::Rename(None), None)
            .is_err()
    );
    Ok(())
}
