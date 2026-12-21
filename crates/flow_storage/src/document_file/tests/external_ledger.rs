use super::{DocumentFile, Failure, Path, create_dir, remove_dir, remove_file};
use crate::{DocumentAccess, Ledger, LedgerFailure as Error};
use flow_domain::{Day, ElementId, GuideChange, MaintenanceChange};

#[test]
fn external_ledger_preserves_originals_and_revision_boundaries() -> Result<(), Error> {
    let dir = Path::new("../../target/flow-external-ledger-198");
    create_dir(dir).map_err(|_| Failure::Write)?;
    let path = dir.join("承認.flowbook");
    let result = revise(&path);
    if path.exists() {
        remove_file(&path).map_err(|_| Failure::Write)?;
    }
    remove_dir(dir).map_err(|_| Failure::Write)?;
    result
}

fn revise(path: &Path) -> Result<(), Error> {
    let mut ledger = Ledger::create(path)?;
    reject_review_only(&mut ledger)?;
    let old = DocumentFile::open(Path::new("fixtures/approval-old.bpmn"))?;
    let new = DocumentFile::open(Path::new("fixtures/approval-new.bpmn"))?;
    assert_eq!(old.access(), DocumentAccess::Import);
    assert_eq!(new.access(), DocumentAccess::Import);
    let id = ledger.register("購買承認", old.process().clone())?;
    let first = ledger.get(id).ok_or(Error::Format)?.revision();
    let day = Day::parse("2026-12-21").ok_or(Error::Format)?;
    let next = Day::parse("2027-01-15").ok_or(Error::Format)?;
    let task = ElementId::parse("approve").map_err(|_| Error::Format)?;
    ledger.change_guide(first, GuideChange::Owner(&task, "購買部長"))?;
    ledger.maintain(
        first,
        day,
        MaintenanceChange::Confirm("初版確認", Some(next)),
    )?;
    ledger.save_draft(id, new.process().clone())?;
    let mut ledger = Ledger::open(path)?;
    let item = ledger.get(id).ok_or(Error::Format)?;
    assert_eq!(item.current(), old.process());
    assert_eq!(item.draft(), Some(new.process()));
    let second = ledger.publish(first, "承認の基準金額を50万円に改訂")?;
    let key = (first, task);
    check_transfer(path, second, &key)?;
    let mut ledger = Ledger::open(path)?;
    ledger.restore(first)?;
    let reopened = Ledger::open(path)?;
    let item = reopened.get(id).ok_or(Error::Format)?;
    assert_eq!(item.current(), new.process());
    assert_eq!(item.draft(), Some(old.process()));
    assert_eq!(item.revisions().count(), 2);
    for doc in [old, new] {
        assert_eq!(super::super::snapshot(doc.path())?.1, doc.bytes);
    }
    Ok(())
}

fn check_transfer(
    path: &Path,
    second: flow_domain::RevisionId,
    key: &flow_domain::GuideKey,
) -> Result<(), Error> {
    let mut ledger = Ledger::open(path)?;
    let item = ledger.get(second.business()).ok_or(Error::Format)?;
    let previous = item.version(key.0).ok_or(Error::Revision)?;
    let current = item.version(second).ok_or(Error::Revision)?;
    assert_eq!(current.reason(), "承認の基準金額を50万円に改訂");
    assert_eq!(current.maintenance().due(), previous.maintenance().due());
    assert_eq!(previous.maintenance().records().len(), 1);
    assert!(current.maintenance().records().is_empty());
    assert!(current.guides().is_empty());
    assert!(item.pending().contains(key));
    ledger.change_guide(second, GuideChange::Transfer(key, &key.1))?;
    let reopened = Ledger::open(path)?;
    let item = reopened.get(second.business()).ok_or(Error::Format)?;
    assert!(item.pending().is_empty());
    let old = item.guide(key).ok_or(Error::Guide)?;
    assert_eq!(old.owner(), "購買部長");
    assert_eq!(item.guide(&(second, key.1.clone())), Some(old));
    Ok(())
}

fn reject_review_only(ledger: &mut Ledger) -> Result<(), Error> {
    let protected = DocumentFile::open(Path::new("fixtures/outer-notes.bpmn"))?;
    assert!(matches!(protected.access(), DocumentAccess::ReadOnly(_)));
    let snapshot = super::super::snapshot(ledger.path())?.1;
    assert_eq!(
        ledger.register("閲覧", protected.process().clone()),
        Err(Error::Unavailable)
    );
    assert_eq!(super::super::snapshot(ledger.path())?.1, snapshot);
    assert_eq!(super::super::snapshot(protected.path())?.1, protected.bytes);
    Ok(())
}
