use super::{EditSession, Edition, PathBuf, Workspace, file_error};
use flow_storage::{Ledger, LedgerFailure};
use flow_view::{BookCommand, BusinessId};

const MISSING: &str = "対象の業務が見つかりません";
type Done = Result<(), &'static str>;

pub(super) fn reason(error: LedgerFailure) -> &'static str {
    match error {
        LedgerFailure::BackupExtension => "拡張子 .flowbackup を指定してください",
        LedgerFailure::BackupVersion => "未対応のバックアップ形式です",
        LedgerFailure::DamagedBackup => {
            "バックアップが破損しています。別のファイルを選んでください"
        }
        LedgerFailure::ChangedSource => {
            "台帳が外部で変更されました。開き直してからバックアップしてください"
        }
        LedgerFailure::ReviewOwner => "見直し担当は120文字以内で入力してください",
        LedgerFailure::Maintenance => "次回予定は明日以降か空欄にしてください",
        LedgerFailure::Version => "未対応の台帳バージョンです",
        LedgerFailure::Format => "台帳の形式または図が不正です。拡張子は .flowbook です",
        LedgerFailure::Size => "台帳の上限（32 MiB）を超えています",
        LedgerFailure::Reason => "改訂理由を1〜120文字で入力してください",
        LedgerFailure::Revision => "対象の版を確認してください",
        LedgerFailure::DraftExists => "保存した下書きがあります。先に改訂を確定してください",
        LedgerFailure::MissingDraft => "工程のある下書きを保存してください",
        LedgerFailure::Guide => "担当は120文字まで。引継先は未登録の工程を選んでください",
        LedgerFailure::Document => "参照できる文書を選んでください（PDF・Office・テキスト・画像）",
        LedgerFailure::Name => "業務名を1〜120文字で入力してください",
        LedgerFailure::Unavailable => "登録する工程または対象の業務を確認してください",
        LedgerFailure::Storage(e) => file_error(flow_view::Language::Ja, e),
    }
}
impl Workspace {
    pub(super) fn draft_dirty(&self, edition: Edition) -> bool {
        match edition {
            Edition::Current(_) | Edition::Historical(_) => false,
            Edition::Draft(id) => self
                .ledger
                .as_ref()
                .and_then(|l| l.get(id))
                .is_none_or(|b| b.working_copy() != self.session.process()),
        }
    }
    fn book(&mut self) -> Result<&mut Ledger, &'static str> {
        self.ledger.as_mut().ok_or("台帳を作成するか開いてください")
    }
    pub(super) fn book_action(&mut self, command: BookCommand<'_>) -> Done {
        if self.job.is_some() {
            return Err("ファイル処理中です");
        }
        match command {
            BookCommand::Create(_) | BookCommand::Open(_) | BookCommand::Recover(..)
                if self.edition.is_some() =>
            {
                Err("新規作成か BPMN を開いてから台帳を切り替えてください")
            }
            BookCommand::Backup(path) => self.book()?.backup(&PathBuf::from(path)).map_err(reason),
            BookCommand::Recover(source, path) => {
                self.ledger = Some(
                    Ledger::recover(&PathBuf::from(source), &PathBuf::from(path))
                        .map_err(reason)?,
                );
                Ok(())
            }
            BookCommand::Create(path) => {
                self.ledger = Some(Ledger::create(&PathBuf::from(path)).map_err(reason)?);
                Ok(())
            }
            BookCommand::Open(path) => {
                self.ledger = Some(Ledger::open(&PathBuf::from(path)).map_err(reason)?);
                Ok(())
            }
            BookCommand::Register(name) => {
                if self.edition.is_some() {
                    return Err("単独の業務図から登録してください");
                }
                let process = self.session.process().clone();
                let id = self.book()?.register(name, process).map_err(reason)?;
                self.file = None;
                self.edition = Some(Edition::Draft(id));
                Ok(())
            }
            BookCommand::Rename(id, name) => self.book()?.rename(id, name).map_err(reason),
            BookCommand::Select(_) | BookCommand::Publish(..) | BookCommand::Restore(_)
                if self.dirty() =>
            {
                Err("作図に戻り変更を保存してください")
            }
            BookCommand::Publish(base, text) => {
                let rev = self.book()?.publish(base, text).map_err(reason)?;
                self.select_edition(Edition::Current(rev))
            }
            BookCommand::Restore(id) => {
                self.book()?.restore(id).map_err(reason)?;
                self.select_edition(Edition::Draft(id.business()))
            }
            BookCommand::Select(edition) => self.select_edition(edition),
        }
    }
    fn select_edition(&mut self, edition: Edition) -> Done {
        let item = self.book()?.get(edition.business()).ok_or(MISSING)?;
        let process = match edition {
            Edition::Current(rev) => {
                if item.revision() != rev {
                    return Err(MISSING);
                }
                item.current()
            }
            Edition::Historical(rev) => {
                if item.revision() == rev {
                    return Err(MISSING);
                }
                item.version(rev).ok_or(MISSING)?.process()
            }
            Edition::Draft(_) => item.working_copy(),
        };
        self.session = EditSession::resume(process.clone()).ok_or(MISSING)?;
        self.file = None;
        self.edition = Some(edition);
        Ok(())
    }
    pub(super) fn guides(
        &mut self,
        change: Option<flow_view::GuideChange<'_>>,
    ) -> Result<flow_view::Sheet, &'static str> {
        if self.job.is_some() {
            return Err("ファイル処理中です");
        }
        let Some(Edition::Current(id) | Edition::Historical(id)) = self.edition else {
            return Err(MISSING);
        };
        if let Some(action) = change {
            if !matches!(self.edition, Some(Edition::Current(_))) {
                return Err("旧版は閲覧専用です");
            }
            self.book()?.change_guide(id, action).map_err(reason)?;
        }
        let item = self.book()?.get(id.business()).ok_or(MISSING)?;
        let version = item.version(id).ok_or(MISSING)?;
        let mut missing = alloc::collections::BTreeSet::new();
        for (key, guide) in version.guides() {
            if !guide.path().is_empty() && !flow_storage::manual_available(guide.path()) {
                missing.insert((id, key.clone()));
            }
        }
        if id == item.revision() {
            for key in item.pending() {
                let guide = item.guide(key).ok_or(MISSING)?;
                if !guide.path().is_empty() && !flow_storage::manual_available(guide.path()) {
                    missing.insert(key.clone());
                }
            }
        }
        Ok(self.sheet().with_missing_guides(missing))
    }
    pub(super) fn save_draft(&mut self, id: BusinessId) -> Done {
        if self.job.is_some() {
            return Err("ファイル処理中です");
        }
        let p = self.session.process().clone();
        self.book()?.save_draft(id, p).map_err(reason)
    }
}

#[test]
fn ledger_current_is_read_only_and_dirty_draft_prevents_switching() -> Done {
    use flow_view::Drawing;
    let mut w = Workspace::blank()?;
    w.apply(
        flow_view::Language::Ja,
        Drawing::Book(BookCommand::Open("../../docs/design/営業部.flowbook")),
    )?;
    let id = BusinessId::new(1).ok_or(MISSING)?;
    let rev = w.book()?.get(id).ok_or(MISSING)?.revision();
    let current = || Drawing::Book(BookCommand::Select(Edition::Current(rev)));
    w.apply(flow_view::Language::Ja, current())?;
    let before = w.session.clone();
    let edit = || Drawing::Edit(flow_edit::Edit::AddLane("監査"));
    assert!(w.apply(flow_view::Language::Ja, edit()).is_err());
    assert!(
        w.apply(flow_view::Language::Ja, Drawing::Save(None))
            .is_err()
    );
    assert_eq!(w.session, before);
    w.apply(
        flow_view::Language::Ja,
        Drawing::Book(BookCommand::Select(Edition::Draft(id))),
    )?;
    assert_ne!(w.session.process(), before.process());
    w.apply(flow_view::Language::Ja, edit())?;
    assert!(w.apply(flow_view::Language::Ja, current()).is_err());
    assert!(w.dirty());
    w.apply(flow_view::Language::Ja, Drawing::Undo)?;
    w.apply(flow_view::Language::Ja, current())?;
    assert_eq!(w.session, before);
    Ok(())
}
