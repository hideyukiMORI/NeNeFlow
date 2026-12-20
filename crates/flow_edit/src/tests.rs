use crate::{EditRejection, EditSession};
use flow_domain::{Bounds, ElementId, LayoutRejection, NodeKind};

mod history;

#[test]
fn first_task_uses_document_coordinates_and_leaves_the_blank_intact() -> Result<(), EditRejection> {
    let blank = EditSession::blank()?;
    let placed = blank.place_task("申請する", 119.0, 232.0)?;
    assert_eq!(
        blank.process().id().map(ElementId::as_str),
        Some("Process_1")
    );
    assert!(blank.process().nodes().is_empty());
    assert!(placed.process().flows().is_empty());
    assert_eq!(placed.process().nodes().len(), 1);
    let task = &placed.process().nodes()[0];
    assert_eq!(task.kind(), NodeKind::Task);
    assert_eq!(task.id().as_str(), "Task_1");
    assert_eq!(task.name(), Some("申請する"));
    let bounds = Bounds::new(119.0, 232.0, 138.0, 76.0).map_err(EditRejection::InvalidLayout)?;
    assert_eq!(task.bounds(), Some(&bounds));
    Ok(())
}

#[test]
fn repeated_names_keep_distinct_stable_ids_across_replays() -> Result<(), EditRejection> {
    let first = EditSession::blank()?.place_task("承認", -10.5, 0.0)?;
    let second = first.place_task("承認", 400.0, 50.25)?;
    let replay = EditSession::blank()?
        .place_task("承認", -10.5, 0.0)?
        .place_task("承認", 400.0, 50.25)?;
    assert_eq!(second, replay);
    assert_eq!(first.process().nodes().len(), 1);
    assert_eq!(second.process().nodes().len(), 2);
    assert_eq!(&second.process().nodes()[..1], first.process().nodes());
    assert_eq!(second.process().nodes()[1].id().as_str(), "Task_2");
    Ok(())
}

#[test]
fn rejection_preserves_the_document_and_next_id() -> Result<(), EditRejection> {
    let first = EditSession::blank()?.place_task("申請する", 119.0, 232.0)?;
    let expected = first.place_task("部長承認", 430.0, 102.0)?;
    for (x, y) in [
        (f64::NAN, 0.0),
        (0.0, f64::INFINITY),
        (f64::NEG_INFINITY, 0.0),
    ] {
        assert_eq!(
            first.place_task("部長承認", x, y),
            Err(EditRejection::InvalidLayout(LayoutRejection::NonFinite))
        );
    }
    assert_eq!(
        first.place_task("　 ", 0.0, 0.0),
        Err(EditRejection::EmptyName)
    );
    assert_eq!(first.place_task("部長承認", 430.0, 102.0)?, expected);
    Ok(())
}
