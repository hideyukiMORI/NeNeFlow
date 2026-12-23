use super::*;
use flow_domain::{AnnotationEdit as A, Artifact};

fn note(s: &EditSession) -> Result<EditSession, EditRejection> {
    s.apply(Edit::Annotation(A::Place {
        text: "確認\n項目",
        x: 520.,
        y: 250.,
    }))
}
fn linked() -> Result<EditSession, EditRejection> {
    let s = note(&EditSession::blank()?.place_task("確認", 40., 40.)?)?;
    s.apply(Edit::Annotation(A::Associate {
        source: &id("Task_1")?,
        target: &id("Annotation_1")?,
    }))
}

#[test]
fn annotation_history_keeps_lines_separate_from_flow() -> Result<(), EditRejection> {
    let s = linked()?;
    let n = &id("Annotation_1")?;
    let edge = &id("Association_1")?;
    let p = s.process();
    assert!(p.flows().is_empty());
    assert_eq!(p.nodes().len(), 1);
    assert_eq!(p.plane().count(), 3);
    assert!(p.annotation_line(edge).is_some());
    let unlinked = s.apply(Edit::Remove(edge))?;
    assert!(unlinked.process().annotation(n).is_some());
    assert_eq!(unlinked.undo().as_ref().map(EditSession::process), Some(p));
    Ok(())
}

#[test]
fn removing_the_note_also_removes_its_association() -> Result<(), EditRejection> {
    let s = linked()?;
    let p = s.process();
    let n = &id("Annotation_1")?;
    let removed = s.apply(Edit::Remove(n))?;
    assert_eq!(removed.process().plane().count(), 1);
    assert!(removed.process().artifacts().is_empty());
    let undo = removed.undo().ok_or(Reject::UnknownNode)?;
    assert_eq!(undo.process(), p);
    assert_eq!(undo.redo(), Some(removed));
    Ok(())
}

#[test]
fn annotation_ids_continue_after_resume() -> Result<(), EditRejection> {
    let first = linked()?;
    let p = first.process();
    let resumed = EditSession::resume(p.clone()).ok_or(EditRejection::ReadOnly)?;
    assert!(
        note(&resumed)?
            .process()
            .annotation(&id("Annotation_2")?)
            .is_some()
    );
    Ok(())
}

#[test]
fn annotation_body_move_resize_and_undo() -> Result<(), EditRejection> {
    let s = linked()?;
    let n = &id("Annotation_1")?;
    let changed = s.apply(Edit::Annotation(A::SetText {
        id: n,
        text: "手順\n A & B < C",
    }))?;
    let moved = changed.apply(Edit::Move {
        id: n,
        x: 390.,
        y: 90.,
    })?;
    let area = moved.apply(Edit::Annotation(A::Resize {
        id: n,
        width: 260.,
        height: 120.,
    }))?;
    let p = area.process();
    assert!(
        matches!(p.annotation(n),Some(Artifact::Annotation{text:Some(t),bounds:b,..}) if t=="手順\n A & B < C" && b.width()==260. && b.height()==120. && b.origin().x()==390.)
    );
    assert_ne!(
        s.process().artifacts()[1].layout(),
        moved.process().artifacts()[1].layout()
    );
    assert_ne!(
        p.artifacts()[1].layout(),
        moved.process().artifacts()[1].layout()
    );
    let back = area
        .undo()
        .and_then(|u| u.undo())
        .and_then(|u| u.undo())
        .ok_or(Reject::UnknownNode)?;
    assert_eq!(back.process(), s.process());
    Ok(())
}

#[test]
fn annotation_scope_and_association_guards() -> Result<(), EditRejection> {
    let s = linked()?;
    let n = &id("Annotation_1")?;
    let task = &id("Task_1")?;
    assert!(s.apply(Edit::Connect { from: task, to: n }).is_err());
    for (source, target) in [(task, n), (n, task), (task, task)] {
        assert!(
            s.apply(Edit::Annotation(A::Associate { source, target }))
                .is_err()
        );
    }
    assert!(
        s.apply(Edit::Annotation(A::Resize {
            id: n,
            width: 0.,
            height: 80.
        }))
        .is_err()
    );
    assert!(
        s.apply(Edit::Annotation(A::Place {
            text: " \n",
            x: 0.,
            y: 0.
        }))
        .is_err()
    );
    assert!(
        embedded()?
            .apply(Edit::Annotation(A::Place {
                text: "内部",
                x: 20.,
                y: 20.
            }))
            .is_err()
    );
    assert!(note(&EditSession::inspect(s.process().clone())).is_err());
    assert!(
        s.apply(Edit::Annotation(A::SetText {
            id: task,
            text: "別"
        }))
        .is_err()
    );
    Ok(())
}
