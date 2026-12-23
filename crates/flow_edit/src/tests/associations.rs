use crate::{Edit, EditRejection, EditSession};
use flow_domain::{DataConnection, DataPlacement, ElementId, NodeKind};

fn key(s: &str) -> Result<ElementId, EditRejection> {
    ElementId::parse(s).map_err(EditRejection::InvalidId)
}

fn diagram() -> Result<EditSession, EditRejection> {
    let first = key("Task_1")?;
    let second = key("Task_2")?;
    EditSession::blank()?
        .place_task("確認", 220., 100.)?
        .apply(Edit::Place {
            kind: NodeKind::ManualTask,
            name: Some("記録"),
            x: 220.,
            y: 300.,
        })?
        .apply(Edit::AddParameter {
            task: &first,
            input: true,
            name: None,
        })?
        .apply(Edit::AddParameter {
            task: &first,
            input: false,
            name: None,
        })?
        .apply(Edit::AddParameter {
            task: &second,
            input: true,
            name: None,
        })?
        .apply(Edit::PlaceData(DataPlacement {
            name: Some("申請"),
            x: 30.,
            y: 100.,
            state: None,
            collection: false,
        }))?
        .apply(Edit::PlaceStore {
            name: Some("台帳"),
            x: 520.,
            y: 100.,
        })
}

fn input<'a>(task: &'a ElementId, slot: &'a ElementId, data: &'a ElementId) -> DataConnection<'a> {
    DataConnection {
        task,
        slot,
        data,
        input: true,
    }
}

#[test]
fn data_association_order_is_independent_of_plane_and_history() -> Result<(), EditRejection> {
    let s = diagram()?;
    let first = &key("Task_1")?;
    let data = &key("DataReference_1")?;
    let bottom = s.apply(Edit::ConnectData(input(
        &key("Task_2")?,
        &key("Parameter_3")?,
        data,
    )))?;
    let output = bottom.apply(Edit::ConnectData(DataConnection {
        task: first,
        slot: &key("Parameter_2")?,
        data: &key("DataReference_2")?,
        input: false,
    }))?;
    check_input(&output, first, data)?;
    Ok(())
}

fn check_input(
    output: &EditSession,
    first: &ElementId,
    data: &ElementId,
) -> Result<(), EditRejection> {
    let slot = &key("Parameter_1")?;
    let link = input(first, slot, data);
    let next = EditSession::resume(output.process().clone())
        .ok_or(EditRejection::ReadOnly)?
        .apply(Edit::ConnectData(link))?;
    let p = next.process();
    let [a, b, c] = p.data_links() else {
        return Err(EditRejection::ReadOnly);
    };
    assert_eq!(a.id.as_str(), "DataAssociation_3");
    assert_eq!(
        (&a.task, &a.data, a.slot.as_ref()),
        (first, data, Some(slot))
    );
    assert!(a.input && !b.input && c.input);
    assert!(a.layout.points()[0].x() < a.layout.points()[1].x());
    assert!(b.layout.points()[0].x() < b.layout.points()[1].x());
    assert_eq!(
        [b, c],
        [
            &output.process().data_links()[0],
            &output.process().data_links()[1]
        ]
    );
    let order: alloc::vec::Vec<_> = p
        .plane()
        .filter_map(|item| {
            if let flow_domain::PlaneItem::DataLink(l) = item {
                Some(&l.id)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(order, [&c.id, &b.id, &a.id]);
    let back = next.undo().ok_or(EditRejection::ReadOnly)?;
    assert_eq!(back.process(), output.process());
    assert_eq!(back.redo().as_ref().map(EditSession::process), Some(p));
    assert_eq!(
        back.apply(Edit::ConnectData(link))?.process().data_links()[0]
            .id
            .as_str(),
        "DataAssociation_4"
    );
    check_remove(&next)
}

fn check_remove(next: &EditSession) -> Result<(), EditRejection> {
    let p = next.process();
    let links = p.data_links();
    let less = next.apply(Edit::RemoveDataLink(&links[1].id))?;
    assert_eq!(less.undo().as_ref().map(EditSession::process), Some(p));
    assert_eq!(less.process().task_links(&links[0].task).count(), 1);
    assert!(less.apply(Edit::Remove(&links[0].data)).is_err());
    let empty = less
        .apply(Edit::RemoveDataLink(&links[0].id))?
        .apply(Edit::RemoveDataLink(&links[2].id))?;
    assert_eq!(empty.process(), diagram()?.process());
    assert!(!empty.process().names_only());
    assert!(empty.apply(Edit::RemoveDataLink(&links[0].id)).is_err());
    Ok(())
}

#[test]
fn data_association_guards_owner_direction_target_and_access() -> Result<(), EditRejection> {
    let s = diagram()?;
    let task = key("Task_1")?;
    let slot = key("Parameter_1")?;
    let reference = key("DataReference_1")?;
    let c = input(&task, &slot, &reference);
    for wrong in [
        DataConnection { input: false, ..c },
        DataConnection {
            slot: &key("Parameter_3")?,
            ..c
        },
        DataConnection {
            task: &key("Task_2")?,
            ..c
        },
        DataConnection {
            data: &key("DataObject_1")?,
            ..c
        },
        DataConnection {
            data: &key("missing")?,
            ..c
        },
    ] {
        assert!(s.apply(Edit::ConnectData(wrong)).is_err());
    }
    check_access(&s, c)
}

fn check_access(s: &EditSession, c: DataConnection<'_>) -> Result<(), EditRejection> {
    let p = s.process();
    assert!(p.connected_data(c.slot.clone(), c).is_err());
    let linked = s.apply(Edit::ConnectData(c))?;
    let inspected = EditSession::inspect(linked.process().clone());
    assert_eq!(
        inspected.apply(Edit::ConnectData(c)),
        Err(EditRejection::ReadOnly)
    );
    assert_eq!(
        inspected.apply(Edit::RemoveDataLink(&linked.process().data_links()[0].id)),
        Err(EditRejection::ReadOnly)
    );
    assert!(
        linked
            .apply(Edit::Move {
                id: c.task,
                x: 120.,
                y: 20.
            })
            .is_err()
    );
    assert!(
        s.apply(Edit::Move {
            id: c.data,
            x: 220.,
            y: 100.
        })?
        .apply(Edit::ConnectData(c))
        .is_err()
    );
    Ok(())
}
