use crate::{Edit, EditRejection, EditSession};
use flow_domain::{
    Bounds, DataItem, DataPlacement, DataState, DataTarget, ElementId, Label, NodeKind,
};
fn id(key: &str) -> Result<ElementId, EditRejection> {
    ElementId::parse(key).map_err(EditRejection::InvalidId)
}
fn place(x: f64) -> Edit<'static> {
    Edit::PlaceData(DataPlacement {
        name: Some("申請書"),
        state: Some("確認中"),
        collection: true,
        x,
        y: 120.,
    })
}

#[test]
fn data_authoring_pair_is_one_step() -> Result<(), EditRejection> {
    let blank = EditSession::blank()?;
    let s = blank.apply(place(40.))?;
    let p = s.process();
    assert!(p.nodes().is_empty() && p.flows().is_empty());
    assert_eq!(p.data().len(), 2);
    assert_eq!(p.data_shapes().count(), 1);
    assert_eq!(p.data()[1].state_name(), Some("確認中"));
    assert!(p.references_collection(&DataTarget::Object(id("DataObject_1")?)));
    let back = s.undo().ok_or(EditRejection::ReadOnly)?;
    assert_eq!(back.process(), blank.process());
    assert_eq!(back.redo().as_ref().map(EditSession::process), Some(p));
    assert_eq!(
        back.apply(place(90.))?.process().data()[1].id(),
        &id("DataReference_2")?
    );
    Ok(())
}

#[test]
fn data_authoring_edits_both_names_and_removes_pair() -> Result<(), EditRejection> {
    let key = &id("DataReference_1")?;
    let s = EditSession::blank()?
        .apply(place(40.))?
        .apply(Edit::Rename {
            id: key,
            name: Some("申請"),
        })?;
    let p = s.process();
    assert_eq!(p.data_definition_name(&p.data()[1]), Some("申請"));
    assert!(matches!(&p.data()[1],DataItem::Reference { name:Some(name),..} if name=="申請"));
    let removed = s.apply(Edit::Remove(key))?;
    assert!(removed.process().data().is_empty());
    assert_eq!(removed.undo().as_ref().map(EditSession::process), Some(p));
    assert!(s.apply(Edit::Remove(&id("DataObject_1")?)).is_err());
    Ok(())
}

fn shared() -> Result<EditSession, EditRejection> {
    let s = EditSession::blank()?.apply(place(40.))?;
    let mut items = s.process().data().to_vec();
    items.insert(
        0,
        DataItem::Reference {
            subject: None,
            id: id("DataObject_5")?,
            name: Some("控え".into()),
            target: DataTarget::Object(id("DataObject_1")?),
            bounds: Bounds::new(100., 20., 36., 50.).map_err(EditRejection::InvalidLayout)?,
            label: Some(Label::positioned(
                Bounds::new(60., 80., 120., 40.).map_err(EditRejection::InvalidLayout)?,
            )),
            state: Some(DataState {
                id: Some(id("DataReference_8")?),
                name: None,
            }),
        },
    );
    EditSession::resume(s.process().clone().with_data(items)).ok_or(EditRejection::ReadOnly)
}

#[test]
fn data_properties_preserve_state_id_and_other_references() -> Result<(), EditRejection> {
    let s = shared()?;
    let key = &id("DataObject_5")?;
    let set = |name| Edit::SetDataState { id: key, name };
    let named = s.apply(set(Some("受領")))?;
    let renamed = named.apply(set(Some("記入済")))?;
    let p = renamed.process();
    assert_eq!(p.data()[0].state_name(), Some("記入済"));
    assert_eq!(
        p.data()[0].state().and_then(|s| s.id.as_ref()),
        Some(&id("DataReference_8")?)
    );
    assert_eq!(p.data()[1..], s.process().data()[1..]);
    assert_eq!(renamed.apply(set(Some("　 ")))?.process(), s.process());
    assert_eq!(p.data_reference_count(&id("DataObject_1")?), 2);
    assert!(
        renamed
            .apply(Edit::SetCollection {
                id: key,
                collection: false
            })
            .is_err()
    );
    assert_eq!(
        renamed.undo().as_ref().map(EditSession::process),
        Some(named.process())
    );
    Ok(())
}

#[test]
fn data_properties_only_record_real_changes() -> Result<(), EditRejection> {
    let key = &id("DataReference_1")?;
    let s = EditSession::blank()?.apply(place(50.))?;
    let clear = || Edit::SetDataState {
        id: key,
        name: None,
    };
    let collection = |value| Edit::SetCollection {
        id: key,
        collection: value,
    };
    let cleared = s.apply(clear())?;
    assert!(cleared.process().data()[1].state().is_none());
    let single = cleared.apply(collection(false))?;
    assert!(
        !single
            .process()
            .references_collection(&DataTarget::Object(id("DataObject_1")?))
    );
    assert_eq!(single.apply(collection(false))?, single);
    assert_eq!(single.apply(collection(true))?.process(), cleared.process());
    let back = single.undo().ok_or(EditRejection::ReadOnly)?;
    assert_eq!(back.apply(clear())?.apply(collection(true))?, back);
    assert_eq!(back.redo().as_ref(), Some(&single));
    assert_eq!(
        back.undo().as_ref().map(EditSession::process),
        Some(s.process())
    );
    Ok(())
}

#[test]
fn data_properties_guard_scope_and_target() -> Result<(), EditRejection> {
    let s = EditSession::blank()?.apply(place(50.))?;
    let p = s.process();
    let key = &id("DataReference_1")?;
    let mut items = p.data().to_vec();
    if let DataItem::Reference { target, .. } = &mut items[1] {
        *target = DataTarget::Store(Some(id("DataObject_1")?));
    }
    let store = EditSession::resume(p.clone().with_data(items)).ok_or(EditRejection::ReadOnly)?;
    check_linked_state(&s, key)?;
    assert!(store.apply(Edit::Remove(key)).is_err());
    for (session, target) in [
        (&s, &id("DataObject_1")?),
        (&s, &id("absent")?),
        (&store, key),
        (&EditSession::inspect(p.clone()), key),
    ] {
        assert!(!session.process().can_edit_data(target));
        assert!(
            session
                .apply(Edit::SetDataState {
                    id: target,
                    name: None
                })
                .is_err()
        );
        assert!(
            session
                .apply(Edit::SetCollection {
                    id: target,
                    collection: false
                })
                .is_err()
        );
    }
    Ok(())
}

fn check_property_link(s: &EditSession, key: &ElementId) -> Result<EditSession, EditRejection> {
    let prop = flow_domain::DataProperty {
        subject: None,
        id: id("field")?,
        name: None,
        state: None,
    };
    let task = s.place_task("確認", 250., 100.)?;
    let task_id = task.process().nodes()[0].id().clone();
    let detached = EditSession::resume(
        task.process()
            .clone()
            .with_properties([(task_id.clone(), alloc::vec![prop])].into()),
    )
    .ok_or(EditRejection::ReadOnly)?;
    assert!(detached.process().can_edit_data(key));
    assert!(detached.apply(Edit::Remove(&task_id)).is_err());
    let drawn = detached.apply(store_at(120.))?;
    assert_eq!(
        drawn.process().task_properties(&task_id),
        detached.process().task_properties(&task_id)
    );
    let point = |x| flow_domain::Waypoint::new(x, 140.).map_err(EditRejection::InvalidLayout);
    let link = flow_domain::DataLink {
        id: id("load")?,
        task: task_id,
        data: key.clone(),
        input: true,
        slot: Some(id("field")?),
        shape_refs: (false, false),
        layout: flow_domain::EdgeLayout::new(alloc::vec![point(86.)?, point(250.)?])
            .map_err(EditRejection::InvalidLayout)?,
    };
    EditSession::resume(
        detached
            .process()
            .clone()
            .with_data_links(alloc::vec![link]),
    )
    .ok_or(EditRejection::ReadOnly)
}

#[test]
fn store_reference_is_independent_and_uses_shared_id_sequence() -> Result<(), EditRejection> {
    let blank = EditSession::blank()?;
    let s = blank.apply(store_at(50.))?;
    let p = s.process();
    assert_eq!(p.data().len(), 1);
    let key = &id("DataReference_1")?;
    assert_eq!(p.data()[0].id(), key);
    assert!(matches!(
        p.data()[0],
        DataItem::Reference {
            target: DataTarget::Store(None),
            ..
        }
    ));
    assert!(p.store_ids().next().is_none() && p.nodes().is_empty());
    let back = s.undo().ok_or(EditRejection::ReadOnly)?;
    assert_eq!(back.process(), blank.process());
    check_reference_ids(&back)
}

#[test]
fn store_reference_rejects_unsafe_operations() -> Result<(), EditRejection> {
    let s = EditSession::blank()?.apply(store_at(50.))?;
    let key = &id("DataReference_1")?;
    let p = s.process();
    let nested = EditSession::blank()?.apply(Edit::Place {
        kind: NodeKind::SubProcess,
        name: None,
        x: 20.,
        y: 10.,
    })?;
    assert!(nested.apply(store_at(50.)).is_err());
    assert!(
        s.apply(Edit::SetCollection {
            id: key,
            collection: true
        })
        .is_err()
    );
    assert!(s.apply(store_at(f64::NAN)).is_err());
    assert!(
        EditSession::inspect(p.clone())
            .apply(store_at(100.))
            .is_err()
    );
    assert!(s.apply(Edit::Connect { from: key, to: key }).is_err());
    Ok(())
}

fn check_reference_ids(back: &EditSession) -> Result<(), EditRejection> {
    let object = back.apply(place(200.))?;
    assert_eq!(object.process().data()[0].id(), &id("DataObject_1")?);
    assert_eq!(object.process().data()[1].id(), &id("DataReference_2")?);
    let continued = EditSession::resume(object.process().clone()).ok_or(EditRejection::ReadOnly)?;
    let third = continued.apply(store_at(50.))?;
    assert_eq!(third.process().data()[2].id(), &id("DataReference_3")?);
    Ok(())
}

fn store_at(x: f64) -> Edit<'static> {
    Edit::PlaceStore {
        name: Some("台帳"),
        x,
        y: 50.,
    }
}

fn shared_store() -> Result<flow_domain::Process, EditRejection> {
    let s = EditSession::blank()?
        .apply(store_at(50.))?
        .apply(store_at(260.))?;
    let mut items = s.process().data().to_vec();
    for item in &mut items {
        if let DataItem::Reference { target, .. } = item {
            *target = DataTarget::Store(Some(id("archive")?));
        }
    }
    if let DataItem::Reference { state, label, .. } = &mut items[0] {
        *state = Some(DataState {
            id: Some(id("state")?),
            name: None,
        });
        *label = Some(Label::positioned(
            Bounds::new(30., 110., 90., 20.).map_err(EditRejection::InvalidLayout)?,
        ));
    }
    let root = flow_domain::RootDefinition::Store {
        attributes: flow_domain::StoreAttributes::EMPTY,
        id: id("archive")?,
        name: Some("共有".into()),
    };
    Ok(s.process()
        .clone()
        .with_data(items)
        .with_roots(alloc::vec![root], alloc::vec![]))
}

#[test]
fn store_attributes_keep_state_identity_and_reject_read_only() -> Result<(), EditRejection> {
    use flow_domain::{RootDefinition, StoreAttributes, StoreField};
    let key = id("archive")?;
    let state_id = id("DataStore_1")?;
    let mut attributes = StoreAttributes::EMPTY;
    attributes.state = Some(DataState {
        id: Some(state_id.clone()),
        name: Some("前".into()),
    });
    let p = shared_store()?.with_roots(
        alloc::vec![RootDefinition::Store {
            id: key.clone(),
            name: None,
            attributes
        }],
        alloc::vec![],
    );
    let clear = || Edit::SetStoreAttribute {
        id: &key,
        field: StoreField::StateName(None),
    };
    assert!(EditSession::inspect(p.clone()).apply(clear()).is_err());
    let s = EditSession::resume(p)
        .ok_or(EditRejection::ReadOnly)?
        .apply(clear())?;
    let RootDefinition::Store { attributes, .. } = &s.process().root_definitions().0[0] else {
        return Err(EditRejection::ReadOnly);
    };
    assert_eq!(
        attributes.state,
        Some(DataState {
            id: Some(state_id),
            name: None
        })
    );
    let reference = s.process().data()[0].id();
    let more = s.apply(Edit::CreateStore {
        id: reference,
        name: "追加",
    })?;
    assert_eq!(more.process().store_ids().last(), Some(&id("DataStore_2")?));
    assert!(
        s.apply(Edit::SetStoreAttribute {
            id: reference,
            field: StoreField::Unlimited(None)
        })
        .is_err()
    );
    Ok(())
}

#[test]
fn store_attributes_edit_independently_and_undo() -> Result<(), EditRejection> {
    use flow_domain::StoreField as Field;
    let p = shared_store()?;
    let key = &id("archive")?;
    let s = EditSession::resume(p.clone()).ok_or(EditRejection::ReadOnly)?;
    let set = |field| Edit::SetStoreAttribute { id: key, field };
    assert!(s.apply(set(Field::Capacity(Some("1.5")))).is_err());
    let capped = s.apply(set(Field::Capacity(Some("003"))))?;
    assert_eq!(capped.apply(set(Field::Capacity(Some("3"))))?, capped);
    let both = capped.apply(set(Field::Unlimited(Some(true))))?;
    let named = both.apply(set(Field::StateName(Some("準備中"))))?;
    assert_eq!(named.process().data(), p.data());
    let undo = named.undo().ok_or(EditRejection::ReadOnly)?;
    assert_eq!(undo.process(), both.process());
    assert_eq!(undo.redo().as_ref(), Some(&named));
    let cleared = named
        .apply(set(Field::Unlimited(None)))?
        .apply(set(Field::Capacity(None)))?
        .apply(set(Field::StateName(None)))?;
    assert_eq!(cleared.process(), &p);
    Ok(())
}

#[test]
fn store_management_rename_is_separate_and_protects_used_root() -> Result<(), EditRejection> {
    let p = shared_store()?;
    let key = &id("archive")?;
    let s = EditSession::resume(p.clone()).ok_or(EditRejection::ReadOnly)?;
    let rename = |name| Edit::RenameStore { id: key, name };
    assert_eq!(p.store_reference_counts().get(key), Some(&2));
    assert!(s.apply(Edit::RemoveStore(key)).is_err());
    let named = s.apply(rename(Some("変更")))?;
    assert_eq!(named.process().data(), p.data());
    let cleared = named.apply(rename(None))?;
    assert!(matches!(
        &cleared.process().root_definitions().0[0],
        flow_domain::RootDefinition::Store { name: None, .. }
    ));
    let undo = cleared.undo().ok_or(EditRejection::ReadOnly)?;
    assert_eq!(undo.apply(rename(Some("変更")))?, undo);
    assert_eq!(undo.redo().as_ref(), Some(&cleared));
    assert_eq!(undo.undo().as_ref().map(EditSession::process), Some(&p));
    Ok(())
}

#[test]
fn store_management_removal_rebuilds_category_index() -> Result<(), EditRejection> {
    use flow_domain::{Category, RootDefinition as Root};
    let store = |key| -> Result<Root, EditRejection> {
        Ok(Root::Store {
            attributes: flow_domain::StoreAttributes::EMPTY,
            id: id(key)?,
            name: Some("共有".into()),
        })
    };
    let category = Root::Category(Category {
        id: id("cat")?,
        name: None,
        values: alloc::vec![(id("v")?, Some("種別".into()))],
    });
    let p = shared_store()?.with_roots(
        alloc::vec![store("unused")?, store("archive")?],
        alloc::vec![store("last")?, category.clone()],
    );
    let s = EditSession::resume(p.clone()).ok_or(EditRejection::ReadOnly)?;
    let removed = s
        .apply(Edit::RemoveStore(&id("unused")?))?
        .apply(Edit::RemoveStore(&id("last")?))?;
    let after = removed.process();
    assert_eq!(after.data(), p.data());
    assert_eq!(after.root_definitions().0, &[store("archive")?]);
    assert_eq!(after.root_definitions().1, &[category]);
    assert_eq!(after.category_value(&id("v")?), Some("種別"));
    let original = removed
        .undo()
        .and_then(|s| s.undo())
        .ok_or(EditRejection::ReadOnly)?;
    assert_eq!(original.process(), &p);
    Ok(())
}

#[test]
fn store_management_rejects_other_ids_and_read_only() -> Result<(), EditRejection> {
    let p = shared_store()?;
    let s = EditSession::resume(p.clone()).ok_or(EditRejection::ReadOnly)?;
    let inspect = EditSession::inspect(p);
    for (session, key) in [
        (&s, "absent"),
        (&s, "DataReference_1"),
        (&inspect, "archive"),
    ] {
        let key = &id(key)?;
        assert!(session.apply(Edit::RemoveStore(key)).is_err());
        assert!(
            session
                .apply(Edit::RenameStore {
                    id: key,
                    name: None
                })
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn store_assignment_shares_and_clears_without_touching_root() -> Result<(), EditRejection> {
    let a = &id("DataReference_1")?;
    let b = &id("DataReference_2")?;
    let key = &id("DataStore_1")?;
    let s = EditSession::blank()?
        .apply(store_at(50.))?
        .apply(store_at(200.))?;
    let first = s.apply(Edit::CreateStore {
        id: a,
        name: "共有",
    })?;
    let assign = || Edit::AssignStore {
        id: b,
        store: Some(key),
    };
    let shared = first.apply(assign())?;
    let mut expected = first.process().data().to_vec();
    if let DataItem::Reference { target, .. } = &mut expected[1] {
        *target = DataTarget::Store(Some(key.clone()));
    }
    assert_eq!(shared.process().data(), expected);
    let removed = shared.apply(Edit::AssignStore { id: b, store: None })?;
    assert_eq!(removed.process(), first.process());
    let undo = removed.undo().ok_or(EditRejection::ReadOnly)?;
    assert_eq!(undo.apply(assign())?, undo);
    assert_eq!(undo.redo().as_ref(), Some(&removed));
    assert_eq!(
        first.undo().as_ref().map(EditSession::process),
        Some(s.process())
    );
    Ok(())
}

#[test]
fn store_assignment_preserves_order_and_reserves_ids() -> Result<(), EditRejection> {
    let key = &id("DataReference_1")?;
    let p = shared_store()?;
    let before = p.root_definitions().0.to_vec();
    let after = flow_domain::RootDefinition::Message {
        id: id("DataStore_7")?,
        name: None,
    };
    let p = p.with_roots(before, alloc::vec![after]);
    let s = EditSession::resume(p.clone()).ok_or(EditRejection::ReadOnly)?;
    let create = || Edit::CreateStore {
        id: key,
        name: "共有",
    };
    let added = s.apply(create())?;
    assert_eq!(
        added.process().store_ids().last(),
        Some(&id("DataStore_8")?)
    );
    let next = added
        .undo()
        .ok_or(EditRejection::ReadOnly)?
        .apply(create())?;
    let (pre, post) = next.process().root_definitions();
    assert_eq!(pre, p.root_definitions().0);
    assert_eq!(&post[..1], p.root_definitions().1);
    assert_eq!(next.process().store_ids().last(), Some(&id("DataStore_9")?));
    let back = next.apply(Edit::AssignStore {
        id: key,
        store: Some(&id("archive")?),
    })?;
    assert_eq!(back.process().data(), p.data());
    assert_eq!(back.process().root_definitions(), (pre, post));
    Ok(())
}

#[test]
fn store_assignment_rejects_invalid_names_ids_and_scopes() -> Result<(), EditRejection> {
    let p = shared_store()?;
    let s = EditSession::resume(p.clone()).ok_or(EditRejection::ReadOnly)?;
    let key = &id("DataReference_1")?;
    assert!(p.with_new_store(key, id("state")?, "登録").is_err());
    assert!(
        s.apply(Edit::CreateStore {
            id: key,
            name: "　 "
        })
        .is_err()
    );
    assert!(
        s.apply(Edit::AssignStore {
            id: key,
            store: Some(&id("external")?)
        })
        .is_err()
    );
    assert!(
        s.apply(Edit::AssignStore {
            id: key,
            store: Some(key)
        })
        .is_err()
    );
    let object = EditSession::blank()?.apply(place(50.))?;
    for item in [&object, &EditSession::inspect(p)] {
        assert!(
            item.apply(Edit::AssignStore {
                id: key,
                store: None
            })
            .is_err()
        );
        assert!(
            item.apply(Edit::CreateStore {
                id: key,
                name: "登録"
            })
            .is_err()
        );
    }
    Ok(())
}

#[test]
fn store_reference_preserves_shared_root_alias_and_state_id() -> Result<(), EditRejection> {
    let p = shared_store()?;
    let key = &id("DataReference_1")?;
    let edit = EditSession::resume(p.clone())
        .ok_or(EditRejection::ReadOnly)?
        .apply(Edit::Rename {
            id: key,
            name: Some("出納"),
        })?
        .apply(Edit::SetDataState {
            id: key,
            name: Some("確認中"),
        })?
        .apply(Edit::Move {
            id: key,
            x: 60.,
            y: 70.,
        })?;
    let item = &edit.process().data()[0];
    assert_eq!(
        item.label().and_then(Label::bounds).map(Bounds::center),
        Some((85., 140.))
    );
    assert_eq!(
        item.state().and_then(|s| s.id.as_ref()),
        Some(&id("state")?)
    );
    assert_eq!(item.state_name(), Some("確認中"));
    assert!(matches!(item,DataItem::Reference{name:Some(n),..} if n=="出納"));
    let removed = edit.apply(Edit::Remove(key))?;
    assert_eq!(removed.process().root_definitions(), p.root_definitions());
    assert_eq!(removed.process().data(), &p.data()[1..]);
    assert_eq!(
        removed.undo().as_ref().map(EditSession::process),
        Some(edit.process())
    );
    Ok(())
}

#[test]
fn data_authoring_shared_target_and_label_are_protected() -> Result<(), EditRejection> {
    let s = shared()?;
    let key = &id("DataObject_5")?;
    let moved = s.apply(Edit::Move {
        id: key,
        x: 125.,
        y: 15.,
    })?;
    assert_eq!(
        moved.process().data()[0]
            .label()
            .and_then(Label::bounds)
            .map(Bounds::center),
        Some((145., 95.))
    );
    let renamed = moved.apply(Edit::Rename {
        id: key,
        name: Some("写し"),
    })?;
    assert_eq!(renamed.process().data()[1..], s.process().data()[1..]);
    assert!(
        s.apply(Edit::Rename {
            id: &id("DataReference_1")?,
            name: Some("変更")
        })
        .is_err()
    );
    let removed = renamed.apply(Edit::Remove(key))?;
    assert_eq!(removed.process().data(), &s.process().data()[1..]);
    let added = removed.apply(place(250.))?;
    assert_eq!(added.process().data()[2].id(), &id("DataObject_6")?);
    assert_eq!(added.process().data()[3].id(), &id("DataReference_9")?);
    Ok(())
}

#[test]
fn data_authoring_prevents_containers_covering_existing_data() -> Result<(), EditRejection> {
    let s = EditSession::blank()?.apply(place(60.))?;
    for kind in [NodeKind::SubProcess, NodeKind::Pool] {
        let container = |x| Edit::Place {
            kind,
            name: Some("受付"),
            x,
            y: 100.,
        };
        assert!(s.apply(container(30.)).is_err());
        let far = s.apply(container(700.))?;
        let key = far.process().nodes()[0].id();
        assert!(
            far.apply(Edit::Move {
                id: key,
                x: 40.,
                y: 110.
            })
            .is_err()
        );
    }
    Ok(())
}

#[test]
fn data_authoring_rejects_wrong_scope_and_invalid_coordinates() -> Result<(), EditRejection> {
    let s = EditSession::blank()?.apply(Edit::Place {
        kind: NodeKind::SubProcess,
        name: Some("受付"),
        x: 30.,
        y: 100.,
    })?;
    assert!(s.apply(place(70.)).is_err());
    assert!(s.apply(place(f64::NAN)).is_err());
    let added = s.apply(place(600.))?;
    let key = &id("DataReference_1")?;
    assert!(
        added
            .apply(Edit::Move {
                id: key,
                x: 60.,
                y: 120.
            })
            .is_err()
    );
    assert!(
        added
            .apply(Edit::Connect {
                from: key,
                to: &id("SubProcess_1")?
            })
            .is_err()
    );
    assert_eq!(
        EditSession::inspect(s.process().clone()).apply(place(600.)),
        Err(EditRejection::ReadOnly)
    );
    Ok(())
}

fn share(object: &ElementId) -> Edit<'_> {
    Edit::PlaceReference {
        object,
        name: Some("照合欄"),
        x: 150.,
        y: 280.,
    }
}

#[test]
fn shared_definition_keeps_distinct_aliases_state_and_link_order() -> Result<(), EditRejection> {
    use flow_domain::ObjectField as F;
    let s = EditSession::blank()?.apply(place(50.))?;
    let first = &id("DataReference_1")?;
    let object = &id("DataObject_1")?;
    let linked = check_property_link(&s, first)?;
    let added = linked.apply(share(object))?;
    let p = added.process();
    assert_eq!(p.data_reference_count(object), 2);
    assert_eq!(&p.data()[..2], linked.process().data());
    let second = &id("DataReference_2")?;
    assert_eq!(p.data()[2].id(), second);
    assert!(p.data()[2].state().is_none());
    let change = |field| Edit::ChangeObject { id: object, field };
    let updated = added
        .apply(change(F::Name(Some("共有"))))?
        .apply(change(F::Collection(Some(false))))?
        .apply(change(F::StateName(Some("有効"))))?
        .apply(Edit::SetDataState {
            id: second,
            name: Some("照合中"),
        })?;
    check_shared_state(p, &updated)?;
    assert!(updated.apply(Edit::Remove(first)).is_err());
    Ok(())
}
fn check_shared_state(
    p: &flow_domain::Process,
    updated: &EditSession,
) -> Result<(), EditRejection> {
    let q = updated.process();
    let back = updated.undo().ok_or(EditRejection::ReadOnly)?;
    assert_eq!(back.redo().as_ref().map(EditSession::process), Some(q));
    assert_same_order(p, q);

    assert_eq!(q.data()[0].state_name(), Some("有効"));
    assert_eq!(p.data()[1], q.data()[1]);
    assert_eq!(q.data_definition_name(&q.data()[1]), Some("共有"));
    assert_eq!(q.data()[2].state_name(), Some("照合中"));
    assert!(matches!(&q.data()[2],DataItem::Reference{name:Some(n),..} if n=="照合欄"));
    Ok(())
}

fn assert_same_order(p: &flow_domain::Process, q: &flow_domain::Process) {
    assert_eq!(p.data_links(), q.data_links());
    assert!(p.plane().map(|x| x.id()).eq(q.plane().map(|x| x.id())));
    assert!(
        p.model()
            .into_iter()
            .map(|x| x.id())
            .eq(q.model().into_iter().map(|x| x.id()))
    );
}

#[test]
fn shared_definition_guards_targets_and_preserves_references_on_undo() -> Result<(), EditRejection>
{
    use flow_domain::ObjectField as F;
    let base = EditSession::blank()?
        .apply(place(50.))?
        .apply(store_at(350.))?;
    let object = &id("DataObject_1")?;
    let next = base.apply(share(object))?;
    let back = next.undo().ok_or(EditRejection::ReadOnly)?;
    assert_eq!(back.process(), base.process());
    assert_eq!(
        back.apply(share(object))?.process().data()[3].id(),
        &id("DataReference_4")?
    );
    let change = |id| Edit::ChangeObject {
        id,
        field: F::Collection(None),
    };
    let read = EditSession::inspect(next.process().clone());
    assert!(read.apply(share(object)).is_err());
    assert!(read.apply(change(object)).is_err());
    check_retained_object(&base, &next, object)
}
fn check_retained_object(
    base: &EditSession,
    next: &EditSession,
    object: &ElementId,
) -> Result<(), EditRejection> {
    use flow_domain::ObjectField as F;
    for bad in ["DataReference_1", "DataReference_2", "unknown"] {
        assert!(next.apply(share(&id(bad)?)).is_err());
        assert!(
            next.apply(Edit::ChangeObject {
                id: &id(bad)?,
                field: F::Collection(None)
            })
            .is_err()
        );
    }
    assert!(next.apply(Edit::Remove(object)).is_err());
    assert!(
        next.apply(Edit::SetCollection {
            id: &id("DataReference_1")?,
            collection: false
        })
        .is_err()
    );
    let one = next.apply(Edit::Remove(&id("DataReference_1")?))?;
    assert_eq!(one.process().data_reference_count(object), 1);
    assert_eq!(one.process().data()[0], base.process().data()[0]);

    Ok(())
}

fn check_linked_state(s: &EditSession, key: &ElementId) -> Result<(), EditRejection> {
    let limited = check_property_link(s, key)?;
    assert!(limited.process().names_only());
    assert!(!limited.process().can_edit_data(key));
    assert!(limited.process().can_set_data_state(key));
    assert!(
        limited
            .apply(Edit::SetCollection {
                id: key,
                collection: false
            })
            .is_err()
    );
    let cleared = limited.apply(Edit::SetDataState {
        id: key,
        name: None,
    })?;
    assert_eq!(cleared.process().data()[1].state(), None);
    assert_eq!(
        limited.process().data_links(),
        cleared.process().data_links()
    );
    assert!(limited.apply(store_at(120.)).is_err());
    Ok(())
}
