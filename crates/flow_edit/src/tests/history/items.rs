use super::*;
use alloc::boxed::Box;
use flow_domain::{ItemChange as Change, ItemKind};

fn create(target: Option<&ElementId>) -> Edit<'_> {
    Edit::Item(Change::Create {
        target,
        kind: ItemKind::Physical,
        collection: false,
    })
}

#[test]
fn declared_and_assigned_together_with_history() -> Result<(), EditRejection> {
    let task = &id("Task_1")?;
    let p = EditSession::blank()?
        .place_task("点検", 50., 50.)?
        .apply(Edit::AddParameter {
            task,
            input: true,
            name: Some("機材"),
        })?;
    let field = &id("Parameter_1")?;
    let key = &id("Item_1")?;
    let typed = p.apply(create(Some(field)))?;
    assert_eq!(
        typed.undo().ok_or(Reject::UnknownNode)?.process(),
        p.process()
    );
    assert_eq!(typed.process().item_usage().get(key), Some(&1));
    assert!(typed.apply(Edit::Item(Change::Remove(key))).is_err());
    assert!(typed.apply(create(Some(task))).is_err());
    assert!(
        typed
            .apply(Edit::Item(Change::Assign {
                target: field,
                subject: Some(task)
            }))
            .is_err()
    );
    let free = typed.apply(Edit::Item(Change::Assign {
        target: field,
        subject: None,
    }))?;
    let deleted = free.apply(Edit::Item(Change::Remove(key)))?;
    assert_eq!(deleted.process(), p.process());
    assert_eq!(
        deleted.undo().ok_or(Reject::UnknownNode)?.process(),
        free.process()
    );
    let again = EditSession::resume(typed.process().clone())
        .ok_or(Reject::InvalidTarget)?
        .apply(create(None))?;
    assert_eq!(
        again.process().item_types().last().map(|v| v.0),
        Some(&id("Item_2")?)
    );
    Ok(())
}

#[test]
fn shared_types_are_checked_on_the_called_page() -> Result<(), EditRejection> {
    let doc = EditSession::blank()?
        .apply(create(None))?
        .apply(Edit::PlaceCall {
            target: flow_domain::CallTarget::Create(flow_domain::CallKind::Process, "確認"),
            x: 50.,
            y: 50.,
        })?;
    let page = &id("Process_2")?;
    let apply = |s: &EditSession, edit: Edit<'_>| s.apply(Edit::OnPage(page, Box::new(edit)));
    let child = apply(
        &doc,
        Edit::PlaceData(flow_domain::DataPlacement {
            name: Some("票"),
            state: None,
            collection: false,
            x: 50.,
            y: 50.,
        }),
    )?;
    let data = child
        .process()
        .diagrams()
        .nth(1)
        .ok_or(Reject::InvalidTarget)?
        .data();
    let key = &id("Item_1")?;
    let change = Edit::Item(Change::Assign {
        target: data[0].id(),
        subject: Some(key),
    });
    let linked = apply(&child, change)?;
    assert!(linked.apply(Edit::Item(Change::Remove(key))).is_err());
    let new = |value| Edit::ChangeObject {
        id: data[0].id(),
        field: flow_domain::ObjectField::Collection(Some(value)),
    };
    assert!(apply(&linked, new(true)).is_err());
    let explicit = apply(&linked, new(false))?;
    assert_eq!(explicit.process().item_usage().get(key), Some(&1));
    explicit.process().check_edit_rules()?;
    Ok(())
}
