use crate::drawing::reason;
use flow_edit::EditSession;
use flow_storage::{DocumentAccess, DocumentFile, FileFailure, ImportLimit};
use flow_view::{Drawing, FileStatus, Sheet};
use std::path::PathBuf;
use std::thread::{Builder, JoinHandle};

mod book;
use flow_view::Edition;
type Job = JoinHandle<Result<DocumentFile, FileFailure>>;

pub(super) struct Workspace {
    ledger: Option<flow_storage::Ledger>,
    edition: Option<Edition>,
    session: EditSession,
    file: Option<alloc::sync::Arc<DocumentFile>>,
    job: Option<(FileStatus, Job)>,
}
impl Workspace {
    pub(super) fn blank() -> Result<Self, &'static str> {
        Ok(Self {
            ledger: None,
            edition: None,
            session: EditSession::blank().map_err(reason)?,
            file: None,
            job: None,
        })
    }
    fn dirty(&self) -> bool {
        if let Some(edition) = self.edition {
            return self.draft_dirty(edition);
        }
        self.file.as_ref().map_or_else(
            || {
                !self.session.process().nodes().is_empty()
                    || !self.session.process().lanes().is_empty()
            },
            |saved| saved.process() != self.session.process(),
        )
    }
    pub(super) fn sheet(&self) -> Sheet {
        let name = self
            .file
            .as_ref()
            .and_then(|f| f.path().file_name())
            .map(|n| n.to_string_lossy().into_owned());
        let status = self.job.as_ref().map_or(FileStatus::Idle, |(s, _)| *s);
        let sheet = Sheet::new(
            self.session.process().clone(),
            self.session.can_undo(),
            self.session.can_redo(),
        )
        .with_file(name, self.dirty(), status)
        .with_external_notice(self.file.as_ref().and_then(|f| source_notice(f.access())));
        match &self.ledger {
            Some(book) => sheet.with_ledger(
                book.path().to_string_lossy().into_owned(),
                book.entries(),
                self.edition,
            ),
            None => sheet,
        }
    }
    pub(super) fn apply(&mut self, request: Drawing<'_>) -> Result<Sheet, &'static str> {
        if matches!(self.job, Some((FileStatus::Opening, _))) && !matches!(request, Drawing::Poll) {
            return Err("開いています");
        }
        if matches!(
            self.edition,
            Some(Edition::Current(_) | Edition::Historical(_))
        ) && matches!(
            request,
            Drawing::Edit(_) | Drawing::Undo | Drawing::Redo | Drawing::Save(_)
        ) {
            return Err("確定版は閲覧専用です");
        }
        match request {
            Drawing::Maintenance(change) => {
                if self.job.is_some() {
                    return Err("ファイル処理中です");
                }
                let day = flow_win32::local_day().ok_or("システムの日付を確認してください")?;
                if let Some((id, action)) = change {
                    self.ledger
                        .as_mut()
                        .ok_or("台帳を開いてください")?
                        .maintain(id, day, action)
                        .map_err(book::reason)?;
                }
                return Ok(self.sheet().on_day(day));
            }
            Drawing::Guides(change) => return self.guides(change),
            Drawing::Book(command) => self.book_action(command)?,
            Drawing::Print { path, theme } => self.print(path, theme)?,
            Drawing::Poll => self.poll()?,
            Drawing::Open(path) => {
                let path = PathBuf::from(path);
                self.start(FileStatus::Opening, move || DocumentFile::open(&path))?;
            }
            Drawing::Save(destination) => self.save(destination)?,
            Drawing::New => {
                if self.job.is_some() {
                    return Err("保存しています");
                }
                let mut next = Self::blank()?;
                next.ledger = self.ledger.take();
                *self = next;
            }
            Drawing::Undo => {
                self.session = self.session.undo().ok_or("取り消せる操作がありません")?
            }
            Drawing::Redo => {
                self.session = self.session.redo().ok_or("やり直せる操作がありません")?
            }
            Drawing::Edit(edit) => self.session = self.session.apply(edit).map_err(reason)?,
        }
        Ok(self.sheet())
    }
    fn print(&self, path: &str, theme: flow_view::Theme) -> Result<(), &'static str> {
        if self.job.is_some() {
            return Err("ファイル処理中です");
        }
        let html = flow_view::print_preview(&self.sheet(), theme)?;
        flow_storage::create_preview(&PathBuf::from(path), &html).map_err(|e| {
            if e == FileFailure::Extension {
                "保存先には新しい .html ファイルを指定してください"
            } else {
                file_error(e)
            }
        })
    }
    fn save(&mut self, destination: Option<&str>) -> Result<(), &'static str> {
        if destination.is_none()
            && let Some(Edition::Draft(id)) = self.edition
        {
            return self.save_draft(id);
        }
        let p = self.session.process().clone();
        if p.is_review_only() {
            return Err("読取専用の図は保存できません");
        }
        if let Some(name) = destination {
            let path = PathBuf::from(name);
            self.start(FileStatus::Saving, move || DocumentFile::create(&path, &p))
        } else {
            let file = self.file.clone().ok_or("保存先を選んでください")?;
            if file.access() != DocumentAccess::Native {
                return Err(file_error(FileFailure::OriginalProtected));
            }
            self.start(FileStatus::Saving, move || file.replace(&p))
        }
    }
    fn start(
        &mut self,
        status: FileStatus,
        task: impl FnOnce() -> Result<DocumentFile, FileFailure> + Send + 'static,
    ) -> Result<(), &'static str> {
        if self.job.is_some() {
            return Err("ファイル処理中です");
        }
        let job = Builder::new()
            .spawn(task)
            .map_err(|_| "ファイル処理を開始できません")?;
        self.job = Some((status, job));
        Ok(())
    }
    fn poll(&mut self) -> Result<(), &'static str> {
        if let Some((status, job)) = self.job.take_if(|(_, job)| job.is_finished()) {
            self.finish(status, job)?;
        }
        Ok(())
    }
    fn finish(&mut self, status: FileStatus, job: Job) -> Result<(), &'static str> {
        let saved = job
            .join()
            .map_err(|_| "ファイル処理が中断されました")?
            .map_err(file_error)?;
        self.accept(status, saved)
    }
    fn accept(&mut self, status: FileStatus, saved: DocumentFile) -> Result<(), &'static str> {
        if status == FileStatus::Opening {
            let process = saved.process().clone();
            self.session = match saved.access() {
                DocumentAccess::ReadOnly(_) => EditSession::inspect(process),
                DocumentAccess::Native | DocumentAccess::Import => {
                    EditSession::resume(process).ok_or("編集対象外のファイルです")?
                }
            };
        }
        self.edition = None;
        self.file = Some(alloc::sync::Arc::new(saved));
        Ok(())
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        if let Some((_, job)) = self.job.take() {
            let _finished = job.join();
        }
    }
}

fn source_notice(access: DocumentAccess) -> Option<&'static str> {
    Some(match access {
        DocumentAccess::Native => return None,
        DocumentAccess::Import => "外部図を編集できます。原本を残して別名で保存します",
        DocumentAccess::ReadOnly(limit) => match limit {
            ImportLimit::Attribute => "読取専用　保持できない属性や型があります",
            ImportLimit::Structure => "読取専用　未対応の要素や並びがあり、対応部分のみ表示します",
            ImportLimit::Extension => "読取専用　拡張情報があり、対応部分のみ表示します",
            ImportLimit::Diagram => "読取専用　図形の情報や参照の一部を保持できません",
            ImportLimit::Annotation => "読取専用　コメントや追加のテキストを保持できません",
            ImportLimit::Version => "読取専用　未対応の形式です。文書の版を確認してください",
            ImportLimit::EditRules => "読取専用　ID・名称・分岐が編集条件に合いません",
        },
    })
}

fn file_error(error: FileFailure) -> &'static str {
    use flow_storage::BpmnFailure;
    match error {
        FileFailure::Read => "ファイルを読めません。場所とアクセス権を確認してください",
        FileFailure::Write => "書き込めません。別の名前やフォルダーで保存してください",
        FileFailure::Extension => "保存先の拡張子は .bpmn を指定してください",
        FileFailure::Conflict => "保存先が既に存在するか、変更されています。別名で保存してください",
        FileFailure::OriginalProtected => "外部の原本は上書きできません。別名で保存してください",
        FileFailure::Format(BpmnFailure::Xml(e)) => crate::xml_reason(e.reason()),
        FileFailure::Format(BpmnFailure::MissingDiagram) => {
            "図形または経路の座標が不足しています。BPMN DI を確認してください"
        }
        FileFailure::Format(BpmnFailure::UnsupportedFormat) => {
            "表示できる工程がありません。対応する業務図を選んでください"
        }
        FileFailure::Format(BpmnFailure::ReviewOnly) => "読取専用の図は保存できません",
        FileFailure::Format(BpmnFailure::TooLarge) => "BPMN がサイズの上限を超えています",
        FileFailure::Format(
            BpmnFailure::InvalidText
            | BpmnFailure::InvalidId
            | BpmnFailure::Edit(_)
            | BpmnFailure::RoundTripMismatch,
        ) => "この図は Flow の保存形式で扱えません。内容を確認してください",
        FileFailure::Verify => "保存データの照合に失敗しました。原本は変更していません",
    }
}

#[test]
fn external_projection_rejects_changes_and_all_save_routes() -> Result<(), &'static str> {
    let mut w = Workspace::blank()?;
    let path = PathBuf::from("../flow_storage/fixtures/external-custom.bpmn");
    let file = DocumentFile::open(&path).map_err(file_error)?;
    assert_eq!(
        file.access(),
        DocumentAccess::ReadOnly(ImportLimit::Attribute)
    );
    w.accept(FileStatus::Opening, file)?;
    let initial = w.session.clone();
    assert!(
        w.apply(Drawing::Edit(flow_edit::Edit::Remove(
            initial.process().nodes()[0].id()
        )))
        .is_err()
    );
    assert!(w.apply(Drawing::Save(None)).is_err());
    assert!(w.apply(Drawing::Save(Some("blocked.bpmn"))).is_err());
    assert!(w.job.is_none() && !w.dirty());
    assert_eq!(w.session, initial);
    w.apply(Drawing::New)?;
    assert!(!w.session.process().is_review_only());
    Ok(())
}

#[test]
fn imported_diagram_cannot_overwrite_original_and_bad_open_keeps_history()
-> Result<(), &'static str> {
    let mut w = Workspace::blank()?;
    let file = DocumentFile::open(&PathBuf::from("../flow_storage/fixtures/approval-old.bpmn"))
        .map_err(file_error)?;
    w.accept(FileStatus::Opening, file)?;
    assert!(w.apply(Drawing::Save(None)).is_err());
    let id = w.session.process().nodes()[0].id().clone();
    w.apply(Drawing::Edit(flow_edit::Edit::Rename {
        id: &id,
        name: Some("申請書作成"),
    }))?;
    let initial = w.session.clone();
    w.apply(Drawing::Open(
        "../flow_storage/fixtures/duplicate-task.bpmn",
    ))?;
    let (status, job) = w.job.take().ok_or("読込が開始されていません")?;
    assert!(matches!(w.finish(status,job),Err(s) if s.contains("重複")));
    assert_eq!(w.session, initial);
    w.apply(Drawing::Undo)?;
    assert!(!w.dirty());
    Ok(())
}

#[test]
fn late_save_does_not_mark_a_newer_edit_clean() -> Result<(), &'static str> {
    let mut workspace = Workspace::blank()?;
    let load = || {
        DocumentFile::open(&PathBuf::from("../flow_storage/fixtures/draft-v1.bpmn"))
            .map_err(file_error)
    };
    workspace.accept(FileStatus::Opening, load()?)?;
    assert!(!workspace.dirty());
    let id = workspace.session.process().nodes()[1].id().clone();
    workspace.apply(Drawing::Edit(flow_edit::Edit::Rename {
        id: &id,
        name: Some("承認"),
    }))?;
    workspace.accept(FileStatus::Saving, load()?)?;
    assert!(workspace.dirty());
    workspace.apply(Drawing::Undo)?;
    assert!(!workspace.dirty());
    workspace.apply(Drawing::Redo)?;
    assert!(workspace.dirty());
    Ok(())
}

#[test]
fn rejection_preserves_history_and_new_starts_blank() -> Result<(), &'static str> {
    let mut w = Workspace::blank()?;
    w.session = w.session.place_task("申請", 40., 50.).map_err(reason)?;
    let id = w.session.process().nodes()[0].id().clone();
    let rename = |name| Drawing::Edit(flow_edit::Edit::Rename { id: &id, name });
    w.apply(rename(Some("購買申請")))?;
    w.apply(Drawing::Undo)?;
    assert!(w.apply(rename(None)).is_err());
    assert_eq!(w.session.process().nodes()[0].name(), Some("申請"));
    w.apply(Drawing::Redo)?;
    assert_eq!(w.session.process().nodes()[0].name(), Some("購買申請"));
    w.apply(Drawing::New)?;
    assert!(w.session.process().nodes().is_empty() && !w.session.can_undo());
    Ok(())
}

#[test]
fn print_failure_leaves_history_and_source_untouched() -> Result<(), &'static str> {
    let mut w = Workspace::blank()?;
    let path = PathBuf::from("../flow_storage/fixtures/draft-v1.bpmn");
    w.accept(
        FileStatus::Opening,
        DocumentFile::open(&path).map_err(file_error)?,
    )?;
    w.apply(Drawing::Edit(flow_edit::Edit::AddLane("受付")))?;
    w.apply(Drawing::Edit(flow_edit::Edit::AddLane("確認")))?;
    w.apply(Drawing::Undo)?;
    let before = w.session.clone();
    let original = w.file.clone();
    assert!(
        w.apply(Drawing::Print {
            path: "invalid.bpmn",
            theme: flow_view::Theme::NAVY
        })
        .is_err()
    );
    assert!(w.job.is_none() && w.dirty() && w.session.can_redo() && w.session.can_undo());
    assert_eq!(w.session, before);
    assert_eq!(
        w.file.as_ref().map(|f| f.path()),
        original.as_ref().map(|f| f.path())
    );
    Ok(())
}
