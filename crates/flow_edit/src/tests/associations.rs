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

#[test]
fn connected_parameters_change_without_touching_routes() -> Result<(), EditRejection> {
    use flow_domain::ParameterChange as Change;
    let task = key("Task_1")?;
    let id = key("Parameter_1")?;
    let linked = diagram()?.apply(Edit::ConnectData(input(
        &task,
        &id,
        &key("DataReference_1")?,
    )))?;
    let change = |change| Edit::ChangeParameter {
        task: &task,
        id: &id,
        change,
    };
    check_link_guards(&linked, &task, &id)?;
    let next = linked
        .apply(change(Change::StateName(Some("未処理"))))?
        .apply(change(Change::Collection(Some(false))))?
        .apply(change(Change::Name(Some("注文"))))?
        .apply(Edit::AddParameter {
            task: &task,
            input: true,
            name: Some("注文"),
        })?;
    let spec = next
        .process()
        .task_io(&task)
        .ok_or(EditRejection::ReadOnly)?;
    assert_eq!(spec.inputs().len(), 2);
    let first = &spec.inputs()[0];
    assert_eq!(first.name.as_deref(), Some("注文"));
    assert_eq!(first.collection, Some(false));
    assert_eq!(
        first.state.as_ref().and_then(|s| s.name.as_deref()),
        Some("未処理")
    );
    assert_eq!(next.process().data_links(), linked.process().data_links());
    let removed = next.apply(Edit::ChangeParameter {
        task: &task,
        id: &spec.inputs()[1].id,
        change: Change::Remove,
    })?;
    let back = removed.undo().ok_or(EditRejection::ReadOnly)?;
    let same = back.apply(change(Change::Collection(Some(false))))?;
    assert_eq!(
        same.redo().as_ref().map(EditSession::process),
        Some(removed.process())
    );
    assert_eq!(same.process(), next.process());
    Ok(())
}

fn check_link_guards(
    linked: &EditSession,
    task: &ElementId,
    id: &ElementId,
) -> Result<(), EditRejection> {
    use flow_domain::ParameterChange as Change;
    let change = |change| Edit::ChangeParameter { task, id, change };
    assert!(linked.apply(change(Change::Remove)).is_err());
    assert!(
        linked
            .apply(Edit::ChangeParameter {
                task: &key("Task_2")?,
                id,
                change: Change::Name(None)
            })
            .is_err()
    );
    assert_eq!(
        EditSession::inspect(linked.process().clone()).apply(change(Change::StateName(Some("a")))),
        Err(EditRejection::ReadOnly)
    );
    Ok(())
}

fn with_links() -> Result<EditSession, EditRejection> {
    let task = &key("Task_1")?;
    let slot = key("Parameter_1")?;
    let data = key("DataReference_1")?;
    let c = input(task, &slot, &data);
    diagram()?
        .apply(Edit::AddParameter {
            task,
            input: true,
            name: None,
        })?
        .apply(Edit::ConnectData(DataConnection {
            slot: &key("Parameter_2")?,
            input: false,
            ..c
        }))?
        .apply(Edit::ConnectData(c))
}

#[test]
fn bend_and_reconnect_by_id_keep_other_edges_and_plane_order() -> Result<(), EditRejection> {
    let s = with_links()?;
    let [a, b] = s.process().data_links() else {
        return Err(EditRejection::ReadOnly);
    };
    let id = &a.id;
    let bends = [flow_domain::Waypoint::new(164., 40.).map_err(|_| EditRejection::ReadOnly)?];
    let bent = s.apply(Edit::SetBends { id, bends: &bends })?;
    let changed = bent.apply(Edit::ReconnectData {
        id,
        target: &key("Parameter_4")?,
    })?;
    let link = &changed.process().data_links()[0];
    assert_eq!(link.layout, bent.process().data_links()[0].layout);
    assert_eq!(link.slot, Some(key("Parameter_4")?));
    let data = &key("DataReference_2")?;
    let next = changed.apply(Edit::ReconnectData { id, target: data })?;
    let p = next.process();
    let link = &p.data_links()[0];
    assert_eq!((&link.id, &link.data, link.input), (id, data, true));
    assert_eq!(&link.layout.points()[1..2], &bends);
    assert_eq!(&p.data_links()[1], b);
    assert!(
        p.plane()
            .map(|x| x.id())
            .eq(s.process().plane().map(|x| x.id()))
    );
    let back = next.undo().ok_or(EditRejection::ReadOnly)?;
    assert_eq!(back.process(), changed.process());
    let same = back.apply(Edit::SetBends { id, bends: &bends })?;
    assert_eq!(same.redo().as_ref().map(EditSession::process), Some(p));
    Ok(())
}

#[test]
fn reject_wrong_owner_direction_path_and_locked_diagram() -> Result<(), EditRejection> {
    let s = with_links()?;
    let id = &s.process().data_links()[0].id;
    for invalid in [
        "DataObject_1",
        "Parameter_2",
        "Parameter_3",
        "missing",
        "Task_2",
    ] {
        assert!(
            s.apply(Edit::ReconnectData {
                id,
                target: &key(invalid)?
            })
            .is_err()
        );
    }
    let hidden = flow_domain::Waypoint::new(240., 130.).map_err(|_| EditRejection::ReadOnly)?;
    assert!(
        s.apply(Edit::SetBends {
            id,
            bends: &[hidden]
        })
        .is_err()
    );
    let point = &s.process().data_links()[0].layout.points()[0];
    assert!(
        s.apply(Edit::SetBends {
            id,
            bends: &[point.clone(), point.clone()]
        })
        .is_err()
    );
    let review = EditSession::inspect(s.process().clone());
    assert_eq!(
        review.apply(Edit::SetBends { id, bends: &[] }),
        Err(EditRejection::ReadOnly)
    );
    assert_eq!(
        review.apply(Edit::ReconnectData {
            id,
            target: &key("Parameter_4")?
        }),
        Err(EditRejection::ReadOnly)
    );
    Ok(())
}

#[test]
fn imported_output_does_not_infer_slot_or_reset_di() -> Result<(), EditRejection> {
    let s = with_links()?;
    let mut links = s.process().data_links().to_vec();
    let link = &mut links[1];
    link.slot = None;
    link.shape_refs = (false, true);
    let id = link.id.clone();
    let s = EditSession::resume(s.process().clone().with_data_links(links))
        .ok_or(EditRejection::ReadOnly)?;
    let moved = s.apply(Edit::ReconnectData {
        id: &id,
        target: &key("DataReference_2")?,
    })?;
    let output = &moved.process().data_links()[1];
    assert_eq!(output.slot, None);
    assert_eq!(output.shape_refs, (false, true));
    assert!(!output.input);
    assert!(output.layout.points()[0].x() < output.layout.points()[1].x());
    let assigned = moved.apply(Edit::ReconnectData {
        id: &id,
        target: &key("Parameter_2")?,
    })?;
    assert_eq!(assigned.process().data_links()[1].layout, output.layout);
    Ok(())
}

#[test]
fn property_has_no_io_sets_and_accepts_both_directions() -> Result<(), EditRejection> {
    use flow_domain::ParameterChange as Change;
    let task = &key("Task_1")?;
    let id = &key("Property_1")?;
    let base = EditSession::blank()?
        .place_task("注文", 200., 60.)?
        .apply(Edit::PlaceStore {
            name: None,
            x: 500.,
            y: 40.,
        })?;
    let add = || Edit::AddProperty { task, name: None };
    let change = |change| Edit::ChangeParameter { task, id, change };
    let s = base
        .apply(add())?
        .apply(change(Change::Name(Some("控え"))))?
        .apply(change(Change::StateName(Some("仮"))))?;
    assert!(s.process().task_io(task).is_none());
    assert!(s.apply(change(Change::Collection(None))).is_err());
    assert!(s.apply(Edit::Remove(task)).is_err());
    check_property_directions(&s, &base, task, id)
}

fn check_property_directions(
    s: &EditSession,
    base: &EditSession,
    task: &ElementId,
    id: &ElementId,
) -> Result<(), EditRejection> {
    use flow_domain::ParameterChange as Change;
    let add = || Edit::AddProperty { task, name: None };
    let change = |change| Edit::ChangeParameter { task, id, change };
    let data = key("DataReference_1")?;
    let c = input(task, id, &data);
    let output = s.apply(Edit::ConnectData(DataConnection { input: false, ..c }))?;
    let both = output.apply(Edit::ConnectData(c))?;
    let links = both.process().data_links();
    assert!(links[0].input && !links[1].input);
    assert!(both.apply(change(Change::Remove)).is_err());
    let one = both.apply(Edit::RemoveDataLink(&links[0].id))?;
    assert!(one.apply(change(Change::Remove)).is_err());
    let none = one.apply(Edit::RemoveDataLink(&links[1].id))?;
    assert_eq!(none.process(), s.process());
    let removed = none.apply(change(Change::Remove))?;
    assert_eq!(removed.process(), base.process());
    assert_eq!(
        removed.undo().as_ref().map(EditSession::process),
        Some(s.process())
    );
    assert_eq!(
        removed.apply(add())?.process().task_properties(task)[0].id,
        key("Property_2")?
    );
    Ok(())
}

#[test]
fn property_guards_task_and_history_while_sharing_with_io() -> Result<(), EditRejection> {
    let task = &key("Task_1")?;
    let other = &key("Task_2")?;
    let p = with_links()?.apply(Edit::AddProperty {
        task,
        name: Some("a"),
    })?;
    let s = EditSession::resume(p.process().clone()).ok_or(EditRejection::ReadOnly)?;
    let next = s.apply(Edit::AddProperty {
        task: other,
        name: None,
    })?;
    assert_eq!(
        next.process().task_properties(other)[0].id,
        key("Property_2")?
    );
    let links = next.process().data_links();
    let target = &key("Property_1")?;
    let edit = |id| Edit::ReconnectData { id, target };
    let changed = next.apply(edit(&links[0].id))?.apply(edit(&links[1].id))?;
    for (a, b) in links.iter().zip(changed.process().data_links()) {
        assert_eq!(a.layout, b.layout);
        assert_eq!(b.slot.as_ref(), Some(target));
    }
    assert!(
        next.apply(Edit::ReconnectData {
            id: &links[0].id,
            target: &key("Property_2")?
        })
        .is_err()
    );
    assert!(
        next.apply(Edit::ChangeParameter {
            task: other,
            id: target,
            change: flow_domain::ParameterChange::Remove
        })
        .is_err()
    );
    assert!(
        EditSession::inspect(next.process().clone())
            .apply(Edit::AddProperty { task, name: None })
            .is_err()
    );
    Ok(())
}
