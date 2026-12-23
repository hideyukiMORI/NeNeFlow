use super::*;
use flow_domain::{IntermediateEvent, MessageTarget as Target};

fn catch(x: f64) -> Edit<'static> {
    Edit::Place {
        kind: NodeKind::Intermediate(IntermediateEvent::MessageCatch),
        name: Some("結果を受信"),
        x,
        y: 100.,
    }
}

#[test]
fn catch_shares_messages_and_protects_declarations() -> Result<(), EditRejection> {
    let a = &id("Catch_1")?;
    let b = &id("Catch_2")?;
    let key = &id("Message_1")?;
    let blank = EditSession::blank()?
        .apply(catch(100.))?
        .apply(catch(300.))?;
    let first = blank.apply(Edit::SetMessage {
        node: a,
        target: Target::Create("観測結果"),
    })?;
    assert_eq!(
        first.undo().as_ref().map(EditSession::process),
        Some(blank.process())
    );
    let shared = first.apply(Edit::SetMessage {
        node: b,
        target: Target::Existing(key),
    })?;
    assert_eq!(shared.process().message_usage().get(key), Some(&2));
    assert!(shared.apply(Edit::RemoveMessage(key)).is_err());
    let one = shared.apply(Edit::Remove(a))?;
    assert!(one.apply(Edit::RemoveMessage(key)).is_err());
    let free = one.apply(Edit::SetMessage {
        node: b,
        target: Target::Clear,
    })?;
    let empty = free.apply(Edit::RemoveMessage(key))?;
    assert_eq!(empty.process().message_ids().count(), 0);
    assert_eq!(
        empty.undo().as_ref().map(EditSession::process),
        Some(free.process())
    );
    assert!(
        empty
            .apply(Edit::SetMessage {
                node: b,
                target: Target::Existing(key)
            })
            .is_err()
    );
    Ok(())
}

#[test]
fn catch_only_receives_from_another_participant() -> Result<(), EditRejection> {
    let s = EditSession::blank()?
        .apply(catch(200.))?
        .place_task("確認", 320., 80.)?
        .apply(Edit::Place {
            kind: NodeKind::Pool,
            name: Some("観測所"),
            x: 120.,
            y: 360.,
        })?;
    let other = &id("Pool_1")?;
    let event = &id("Catch_1")?;
    let task = &id("Task_1")?;
    assert!(
        s.apply(Edit::Connect {
            from: event,
            to: other
        })
        .is_err()
    );
    assert!(
        s.apply(Edit::SetMessage {
            node: task,
            target: Target::Create("不可")
        })
        .is_err()
    );
    let p = s
        .apply(Edit::Connect {
            from: other,
            to: event,
        })?
        .apply(Edit::Connect {
            from: event,
            to: task,
        })?;
    assert!(!p.process().flows()[0].is_message());
    assert!(p.process().flows()[1].is_message());
    let new = p.apply(Edit::SetMessage {
        node: event,
        target: Target::Create("測定"),
    })?;
    assert_eq!(new.process().flows(), p.process().flows());
    let removed = new.apply(Edit::Remove(event))?;
    assert!(removed.process().flows().is_empty());
    assert_eq!(removed.process().message_ids().count(), 1);
    new.process().check_edit_rules()?;
    Ok(())
}

#[test]
fn catch_uses_global_messages_inside_a_called_process() -> Result<(), EditRejection> {
    let s = EditSession::blank()?
        .apply(catch(80.))?
        .apply(Edit::SetMessage {
            node: &id("Catch_1")?,
            target: Target::Create("記録"),
        })?
        .apply(Edit::PlaceCall {
            target: flow_domain::CallTarget::Create(flow_domain::CallKind::Process, "観測"),
            x: 240.,
            y: 80.,
        })?;
    let page = &id("Process_2")?;
    let key = &id("Message_1")?;
    let second = s
        .apply(Edit::OnPage(page, alloc::boxed::Box::new(catch(100.))))?
        .apply(Edit::OnPage(
            page,
            alloc::boxed::Box::new(Edit::SetMessage {
                node: &id("Catch_2")?,
                target: Target::Existing(key),
            }),
        ))?;
    let removed = second.apply(Edit::Remove(&id("Catch_1")?))?;
    assert!(removed.apply(Edit::RemoveMessage(key)).is_err());
    removed.process().check_edit_rules()?;
    Ok(())
}
