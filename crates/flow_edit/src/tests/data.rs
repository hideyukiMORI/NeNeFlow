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
