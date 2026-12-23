use crate::{Edit, EditRejection, EditSession};
use flow_domain::{ElementId, NodeKind};

fn parameter(task: &ElementId, input: bool) -> Edit<'_> {
    Edit::AddParameter {
        task,
        input,
        name: Some("申請 & 回答"),
    }
}

#[test]
fn task_parameter_is_one_step_and_allows_further_drawing() -> Result<(), EditRejection> {
    for kind in [NodeKind::Task, NodeKind::ManualTask, NodeKind::UserTask] {
        let start = EditSession::blank()?.apply(Edit::Place {
            kind,
            name: Some("受付"),
            x: 30.,
            y: 40.,
        })?;
        let task = start.process().nodes()[0].id();
        let first = start.apply(parameter(task, false))?;
        let back = first.undo().ok_or(EditRejection::ReadOnly)?;
        assert_eq!(back.process(), start.process());
        assert_eq!(
            back.redo().as_ref().map(EditSession::process),
            Some(first.process())
        );
        let output = first
            .process()
            .task_io(task)
            .ok_or(EditRejection::ReadOnly)?;
        assert!(output.input_sets()[0].members.is_empty());
        assert_eq!(output.output_sets()[0].members[0].as_str(), "Parameter_1");
        let next = back.apply(parameter(task, true))?;
        assert!(!next.can_redo());
        assert_eq!(
            next.process()
                .task_io(task)
                .ok_or(EditRejection::ReadOnly)?
                .inputs()[0]
                .id
                .as_str(),
            "Parameter_2"
        );
        check_resumed(&first, task, output)?;
    }
    Ok(())
}

fn check_resumed(
    first: &EditSession,
    task: &ElementId,
    output: &flow_domain::IoSpecification,
) -> Result<(), EditRejection> {
    let second = EditSession::resume(first.process().clone())
        .ok_or(EditRejection::ReadOnly)?
        .apply(parameter(task, true))?
        .place_task("次", 280., 40.)?;
    let moved = second.apply(Edit::Move {
        id: task,
        x: 60.,
        y: 50.,
    })?;
    let spec = moved
        .process()
        .task_io(task)
        .ok_or(EditRejection::ReadOnly)?;
    assert_eq!(spec.outputs(), output.outputs());
    assert_eq!(spec.inputs()[0].name.as_deref(), Some("申請 & 回答"));
    assert_eq!(spec.inputs()[0].id.as_str(), "Parameter_2");
    assert_eq!(spec.input_sets()[0].members[0], spec.inputs()[0].id);
    assert!(second.apply(Edit::Remove(task)).is_err());
    let reduced = second.apply(Edit::Remove(second.process().nodes()[1].id()))?;
    assert_eq!(reduced.process().task_io(task), Some(spec));
    Ok(())
}

#[test]
fn task_parameter_rejects_read_only_collisions_and_other_kinds() -> Result<(), EditRejection> {
    let s = EditSession::blank()?
        .place_task("工程", 30., 40.)?
        .apply(Edit::Place {
            kind: NodeKind::ServiceTask,
            name: Some("転記"),
            x: 200.,
            y: 40.,
        })?;
    let p = s.process();
    let task = p.nodes()[0].id();
    assert!(p.added_parameter(task, task.clone(), (true, None)).is_err());
    assert!(s.apply(parameter(p.nodes()[1].id(), true)).is_err());
    assert_eq!(
        EditSession::inspect(p.clone()).apply(parameter(task, true)),
        Err(EditRejection::ReadOnly)
    );
    Ok(())
}

fn key(value: &str) -> Result<ElementId, EditRejection> {
    ElementId::parse(value).map_err(EditRejection::InvalidId)
}

#[test]
fn last_parameter_removes_only_minimal_spec() -> Result<(), EditRejection> {
    use flow_domain::{IoSpecification, ParameterChange};
    let start = EditSession::blank()?.place_task("確認", 40., 40.)?;
    let task = start.process().nodes()[0].id();
    let output = start.apply(parameter(task, false))?;
    let p = output.process();
    let spec = p.task_io(task).ok_or(EditRejection::ReadOnly)?;
    let id = &spec.outputs()[0].id;
    let change = || Edit::ChangeParameter {
        task,
        id,
        change: ParameterChange::Remove,
    };
    let deleted = output.apply(change())?;
    assert_eq!(deleted.process(), start.process());
    assert_eq!(deleted.undo().as_ref().map(EditSession::process), Some(p));
    let mut named = spec.output_sets().to_vec();
    named[0].name = Some("結果".into());
    let sets = spec.output_sets().to_vec();
    for (key, output_sets) in [
        (Some(key("spec")?), sets.clone()),
        (None, named),
        (
            None,
            alloc::vec![sets[0].clone(), flow_domain::IoSet::new(None, None)],
        ),
    ] {
        let io = IoSpecification::new(
            key,
            (alloc::vec![], spec.input_sets().to_vec()),
            (spec.outputs().to_vec(), output_sets),
        )
        .ok_or(EditRejection::ReadOnly)?;
        let external = p.clone().with_task_io([(task.clone(), io)].into());
        assert!(!external.can_remove_parameter(task, id));
        assert!(
            external
                .changed_parameter(task, id, ParameterChange::Remove)
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn all_sets_and_state_identity_survive_updates() -> Result<(), EditRejection> {
    use flow_domain::{DataState, IoSet, ParameterChange};
    let start = EditSession::blank()?.place_task("受付", 10., 10.)?;
    let task = start.process().nodes()[0].id();
    let diagram = start
        .apply(parameter(task, true))?
        .apply(parameter(task, true))?;
    let spec = diagram
        .process()
        .task_io(task)
        .ok_or(EditRejection::ReadOnly)?;
    let io = multiple_sets(spec)?;
    let output = io.output_sets().to_vec();
    let a = &spec.inputs()[0].id;
    let b = &spec.inputs()[1].id;
    let p = diagram
        .process()
        .clone()
        .with_task_io([(task.clone(), io)].into());
    let next = EditSession::resume(p)
        .ok_or(EditRejection::ReadOnly)?
        .apply(Edit::ChangeParameter {
            task,
            id: b,
            change: ParameterChange::StateName(None),
        })?
        .apply(Edit::ChangeParameter {
            task,
            id: a,
            change: ParameterChange::Remove,
        })?;
    let io = next
        .process()
        .task_io(task)
        .ok_or(EditRejection::ReadOnly)?;
    assert_eq!(
        io.inputs()[0].state,
        Some(DataState {
            id: Some(key("state")?),
            name: None
        })
    );
    assert_eq!(io.output_sets(), &output);
    assert_eq!(io.input_sets()[0].members, alloc::vec![b.clone()]);
    assert_eq!(io.input_sets()[0].while_executing, alloc::vec![b.clone()]);
    assert!(io.input_sets()[0].optional.is_empty());
    assert_eq!(io.input_sets()[1], IoSet::new(Some(key("other")?), None));
    Ok(())
}

fn multiple_sets(
    spec: &flow_domain::IoSpecification,
) -> Result<flow_domain::IoSpecification, EditRejection> {
    use flow_domain::{DataState, IoSet, IoSpecification};
    let mut items = spec.inputs().to_vec();
    let a = &spec.inputs()[0].id;
    let b = &spec.inputs()[1].id;
    items[1].state = Some(DataState {
        id: Some(key("state")?),
        name: Some("元".into()),
    });
    let mut set = spec.input_sets()[0].clone();
    set.optional.push(a.clone());
    set.while_executing.push(b.clone());
    let mut other = IoSet::new(Some(key("other")?), None);
    other.members.push(a.clone());
    other.while_executing.push(a.clone());
    let mut output = spec.output_sets().to_vec();
    output[0].counterparts.push(key("other")?);
    IoSpecification::new(
        None,
        (items, alloc::vec![set, other]),
        (alloc::vec![], output),
    )
    .ok_or(EditRejection::ReadOnly)
}
