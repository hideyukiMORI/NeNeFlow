mod external_ledger;
use super::OpenOptionsExt;
use super::{DocumentFile, Failure};
use std::fs::File;
use std::fs::{create_dir, remove_dir, remove_file};
use std::io::Write;
use std::path::Path;

#[test]
fn external_bpmn_is_only_saved_to_a_fresh_name() -> Result<(), Failure> {
    use crate::DocumentAccess;
    let source = Path::new("fixtures/approval-old.bpmn");
    let input = DocumentFile::open(source)?;
    assert_eq!(input.access(), DocumentAccess::Import);
    let changed = input
        .process()
        .renamed(input.process().nodes()[0].id(), Some("申請を確認"))
        .map_err(|_| Failure::Verify)?;
    assert!(matches!(
        input.replace(&changed),
        Err(Failure::OriginalProtected)
    ));
    assert!(matches!(
        DocumentFile::create(source, &changed),
        Err(Failure::Conflict)
    ));
    let dir = Path::new("../../target/flow-external-73");
    create_dir(dir).map_err(|_| Failure::Write)?;
    let dest = dir.join("承認.bpmn");
    let result = DocumentFile::create(&dest, &changed).and_then(|_| DocumentFile::open(&dest));
    if dest.exists() {
        remove_file(&dest).map_err(|_| Failure::Write)?;
    }
    remove_dir(dir).map_err(|_| Failure::Write)?;
    let reopened = result?;
    assert_eq!(reopened.process(), &changed);
    assert_eq!(reopened.access(), DocumentAccess::Native);
    assert_eq!(super::snapshot(source)?.1, input.bytes);
    Ok(())
}

#[test]
fn verified_replacement_protects_original_and_external_changes() -> Result<(), Failure> {
    let dir = Path::new("../../target/flow-file-roundtrip-72");
    create_dir(dir).map_err(|_| Failure::Write)?;
    let path = dir.join("購買申請.bpmn");
    let outcome = exercise(dir, &path);
    if path.exists() {
        remove_file(&path).map_err(|_| Failure::Write)?;
    }
    remove_dir(dir).map_err(|_| Failure::Write)?;
    outcome
}

fn exercise(dir: &Path, path: &Path) -> Result<(), Failure> {
    let fixture = DocumentFile::open(Path::new("fixtures/draft-v1.bpmn"))?;
    let p = fixture.process();
    let changed = p
        .renamed(p.nodes()[1].id(), Some("承認"))
        .map_err(|_| Failure::Verify)?;
    let saved = DocumentFile::create(path, p)?;
    assert!(matches!(
        DocumentFile::create(path, &changed),
        Err(Failure::Conflict)
    ));
    assert!(matches!(
        DocumentFile::create(&dir.join("missing/file.bpmn"), p),
        Err(Failure::Write)
    ));
    lock_original(path, &saved, &changed)?;
    assert_eq!(DocumentFile::open(path)?.bytes, fixture.bytes);
    let next = saved.replace(&changed)?;
    assert_eq!(DocumentFile::open(path)?.process(), &changed);
    assert!(matches!(saved.replace(p), Err(Failure::Conflict)));
    assert_eq!(DocumentFile::open(path)?.bytes, next.bytes);
    check_external(path, &next, p)
}
fn check_external(
    path: &Path,
    next: &DocumentFile,
    p: &flow_domain::Process,
) -> Result<(), Failure> {
    File::create(path)
        .and_then(|mut f| f.write_all(b"outside"))
        .map_err(|_| Failure::Write)?;
    assert!(matches!(next.replace(p), Err(Failure::Conflict)));
    assert_eq!(super::snapshot(path)?.1, b"outside");
    Ok(())
}
fn lock_original(
    path: &Path,
    saved: &DocumentFile,
    changed: &flow_domain::Process,
) -> Result<(), Failure> {
    let lock = File::options()
        .read(true)
        .share_mode(0)
        .open(path)
        .map_err(|_| Failure::Read)?;
    assert!(saved.replace(changed).is_err());
    drop(lock);
    Ok(())
}

#[test]
fn preview_publication_protects_existing_files_and_bpmn() -> Result<(), Failure> {
    let dir = Path::new("../../target/flow-preview-75");
    create_dir(dir).map_err(|_| Failure::Write)?;
    let path = dir.join("印刷.html");
    let result = preview_files(dir, &path);
    if path.exists() {
        remove_file(&path).map_err(|_| Failure::Write)?;
    }
    remove_dir(dir).map_err(|_| Failure::Write)?;
    result
}
fn preview_files(dir: &Path, path: &Path) -> Result<(), Failure> {
    assert_eq!(
        super::create_preview(&dir.join("図.bpmn"), "test"),
        Err(Failure::Extension)
    );
    let sample = "<html>申請者と承認者</html>";
    super::create_preview(path, sample)?;
    assert_eq!(
        super::create_preview(path, "changed"),
        Err(Failure::Conflict)
    );
    assert_eq!(super::snapshot(path)?.1, sample.as_bytes());
    Ok(())
}

#[test]
fn ledger_reopens_same_names_and_rejects_stale_writes() -> Result<(), crate::LedgerFailure> {
    let dir = Path::new("../../target/flow-book-76");
    create_dir(dir).map_err(|_| Failure::Write)?;
    let path = dir.join("台帳.flowbook");
    let result = ledger_exercise(&path);
    if path.exists() {
        remove_file(&path).map_err(|_| Failure::Write)?;
    }
    remove_dir(dir).map_err(|_| Failure::Write)?;
    result
}
fn ledger_exercise(path: &Path) -> Result<(), crate::LedgerFailure> {
    use crate::{Ledger, LedgerFailure as Error};
    let p = DocumentFile::open(Path::new("fixtures/draft-v1.bpmn"))?
        .process()
        .clone();
    let mut book = Ledger::create(path)?;
    let a = book.register("申請", p.clone())?;
    let b = book.register("申請", p.clone())?;
    assert_ne!(a, b);
    let original = book.entries();
    let mut stale = Ledger::open(path)?;
    book.rename(a, "購買申請")?;
    let draft = p
        .renamed(p.nodes()[1].id(), Some("下書きの作業"))
        .map_err(|_| Error::Format)?;
    book.save_draft(a, draft.clone())?;
    assert_eq!(
        stale.rename(b, "競合"),
        Err(Error::Storage(Failure::Conflict))
    );
    assert_eq!(stale.entries(), original);
    let reopened = Ledger::open(path)?;
    let updated = reopened.get(a).ok_or(Error::Format)?;
    assert_eq!(updated.name(), "購買申請");
    assert_eq!(updated.current(), &p);
    assert_eq!(updated.draft(), Some(&draft));
    assert_eq!(updated.revision(), original[0].revision());
    assert_eq!(reopened.get(b), Some(&original[1]));
    Ok(())
}

#[test]
fn ledger_revision_migrates_and_preserves_history_on_conflict() -> Result<(), crate::LedgerFailure>
{
    let dir = Path::new("../../target/flow-book-77");
    create_dir(dir).map_err(|_| Failure::Write)?;
    let path = dir.join("改訂.flowbook");
    let result = revision_exercise(&path);
    if path.exists() {
        remove_file(&path).map_err(|_| Failure::Write)?;
    }
    remove_dir(dir).map_err(|_| Failure::Write)?;
    result
}
fn revision_exercise(path: &Path) -> Result<(), crate::LedgerFailure> {
    use crate::{Ledger, LedgerFailure as Error};
    let old = super::snapshot(Path::new("../../docs/design/営業部.flowbook"))?.1;
    super::store(path, &old, None, None)?;
    let mut book = Ledger::open(path)?;
    let mut stale = Ledger::open(path)?;
    let original = book.entries();
    let first = original[0].revision();
    assert_eq!(book.publish(first, "  "), Err(Error::Reason));
    assert_eq!(book.publish(first, "a\nb"), Err(Error::Reason));
    assert_eq!(
        book.publish(original[1].revision(), "変更"),
        Err(Error::MissingDraft)
    );
    assert_eq!(super::snapshot(path)?.1, old);
    let second = book.publish(first, "  決裁者変更 ")?;
    assert_eq!(second.number(), 2);
    assert_eq!(book.publish(first, "変更"), Err(Error::Revision));
    assert_eq!(
        stale.publish(first, "競合"),
        Err(Error::Storage(Failure::Conflict))
    );
    assert_eq!(stale.entries(), original);
    verify_publication(path, &original, second)?;
    verify_restored(path, &original, second)
}
fn verify_publication(
    path: &Path,
    original: &[flow_domain::Business],
    second: flow_domain::RevisionId,
) -> Result<(), crate::LedgerFailure> {
    use crate::{Ledger, LedgerFailure as Error};
    let first = original[0].revision();
    let mut reopened = Ledger::open(path)?;
    let current = reopened.get(first.business()).ok_or(Error::Revision)?;
    assert_eq!(current.revision(), second);
    assert_eq!(current.draft(), None);
    assert_eq!(Some(current.current()), original[0].draft());
    assert_eq!(
        current.version(second).map(|v| v.reason()),
        Some("決裁者変更")
    );
    assert_eq!(current.version(first), original[0].version(first));
    assert_eq!(reopened.restore(second), Err(Error::Revision));
    reopened.restore(first)?;
    assert_eq!(reopened.restore(first), Err(Error::DraftExists));
    Ok(())
}
fn verify_restored(
    path: &Path,
    original: &[flow_domain::Business],
    second: flow_domain::RevisionId,
) -> Result<(), crate::LedgerFailure> {
    use crate::{Ledger, LedgerFailure as Error};
    let first = original[0].revision();
    let mut restored = Ledger::open(path)?;
    let item = restored.get(first.business()).ok_or(Error::Revision)?;
    assert_eq!(item.draft(), Some(original[0].current()));
    assert_eq!(item.revision(), second);
    let third = restored.publish(second, "復旧")?;
    let history = Ledger::open(path)?.entries();
    assert_eq!(third.number(), 3);
    assert_eq!(history[0].version(first), original[0].version(first));
    assert_eq!(
        history[0].version(second).map(|v| v.process()),
        original[0].draft()
    );
    assert_eq!(history[0].current(), original[0].current());
    assert_eq!(history[1], original[1]);
    Ok(())
}

#[test]
fn backup_keeps_versions_guides_drafts_and_checks_in_a_new_location()
-> Result<(), crate::LedgerFailure> {
    let dir = Path::new("../../target/flow-backup-80");
    create_dir(dir).map_err(|_| Failure::Write)?;
    let dest = dir.join("復元先");
    create_dir(&dest).map_err(|_| Failure::Write)?;
    let result = backup_roundtrip(dir, &dest);
    for path in [
        dir.join("台帳.flowbook"),
        dir.join("保管.flowbackup"),
        dest.join("台帳.flowbook"),
        dir.join("破損.flowbackup"),
    ] {
        if path.exists() {
            remove_file(path).map_err(|_| Failure::Write)?;
        }
    }
    remove_dir(dest).map_err(|_| Failure::Write)?;
    remove_dir(dir).map_err(|_| Failure::Write)?;
    result
}

fn backup_roundtrip(dir: &Path, empty: &Path) -> Result<(), crate::LedgerFailure> {
    use crate::{Ledger, LedgerFailure as Error};
    let source = dir.join("台帳.flowbook");
    let archive = dir.join("保管.flowbackup");
    let dest = empty.join("台帳.flowbook");
    let initial = super::snapshot("../../docs/design/担当引継ぎ.flowbook".as_ref())?.1;
    super::store(&source, &initial, None, None)?;
    let stale = Ledger::open(&source)?;
    let book = backup_fixture(&source)?;
    let before = super::snapshot(&source)?.1;
    assert_eq!(stale.backup(&archive), Err(Error::ChangedSource));
    book.backup(&archive)?;
    let packed = super::snapshot(&archive)?.1;
    verify_recovery(&book, &archive, &dest)?;
    assert_eq!(super::snapshot(&dest)?.1, before);
    assert_eq!(super::snapshot(&source)?.1, before);
    assert_eq!(super::snapshot(&archive)?.1, packed);
    Ok(())
}
fn backup_fixture(source: &Path) -> Result<crate::Ledger, crate::LedgerFailure> {
    use crate::{Ledger, LedgerFailure as Error};
    use flow_domain::{Day, MaintenanceChange as Change};
    let mut book = Ledger::open(source)?;
    let entry = &book.entries()[0];
    assert!(!entry.pending().is_empty());
    let id = entry.revision();
    let day = Day::parse("2026-12-20").ok_or(Error::Format)?;
    let next = Day::parse("2027-03-15").ok_or(Error::Format)?;
    book.maintain(id, day, Change::Owner("購買部長"))?;
    book.maintain(id, day, Change::Confirm("確認", Some(next)))?;
    book.save_draft(id.business(), entry.current().clone())?;
    Ok(book)
}
fn verify_recovery(
    book: &crate::Ledger,
    archive: &Path,
    dest: &Path,
) -> Result<(), crate::LedgerFailure> {
    use crate::{Ledger, LedgerFailure as Error};
    let source = book.path();
    let dir = source.parent().ok_or(Error::Format)?;
    assert_eq!(book.backup(archive), Err(Error::Storage(Failure::Conflict)));
    assert_eq!(
        Ledger::recover(archive, source).err(),
        Some(Error::Storage(Failure::Conflict))
    );
    backup_rejections(dir, &super::snapshot(archive)?.1, dest)?;
    let (temporary, handle) = super::reserve(dest)?;
    drop(super::stage(
        handle,
        &temporary,
        &super::snapshot(source)?.1,
        None,
    )?);
    assert!(!dest.exists());
    let recovered = Ledger::recover(archive, dest)?;
    remove_file(temporary).map_err(|_| Failure::Write)?;
    assert_eq!(recovered.path(), dest);
    assert_eq!(recovered.entries(), book.entries());
    assert_eq!(Ledger::open(dest)?.entries(), book.entries());
    Ok(())
}
fn backup_rejections(dir: &Path, packed: &[u8], dest: &Path) -> Result<(), crate::LedgerFailure> {
    use crate::{Ledger, LedgerFailure as Error};
    let partial = dir.join("破損.flowbackup");
    super::store(&partial, &packed[..packed.len() - 1], None, None)?;
    assert_eq!(
        Ledger::recover(&partial, dest).err(),
        Some(Error::DamagedBackup)
    );
    assert!(!dest.exists());
    assert_eq!(
        Ledger::recover(&partial, &dir.join("invalid.txt")).err(),
        Some(Error::Format)
    );
    let archive = dir.join("保管.flowbackup");
    assert_eq!(
        Ledger::recover(&archive, &dir.join("missing/台帳.flowbook")).err(),
        Some(Error::Storage(Failure::Write))
    );
    assert!(!dest.exists());
    Ok(())
}
