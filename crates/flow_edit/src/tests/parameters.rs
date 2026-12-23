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
