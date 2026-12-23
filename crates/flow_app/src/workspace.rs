use crate::drawing::reason;
use flow_edit::EditSession;
use flow_storage::{DocumentAccess, DocumentFile, FileFailure, ImportLimit};
use flow_view::{Drawing, DrawingMessage, ExternalNotice, FileStatus, Language, Sheet};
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
            session: EditSession::blank().map_err(|e| reason(Language::Ja, e))?,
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
                self.session.process().has_drawing()
                    || self.session.process().store_ids().next().is_some()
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
    fn check_request(&self, language: Language, request: &Drawing<'_>) -> Result<(), &'static str> {
        if matches!(self.job, Some((FileStatus::Opening, _))) && !matches!(request, Drawing::Poll) {
            return Err(DrawingMessage::Opening.text(language));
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
        Ok(())
    }
    pub(super) fn apply(
        &mut self,
        language: Language,
        request: Drawing<'_>,
    ) -> Result<Sheet, &'static str> {
        self.check_request(language, &request)?;
        match request {
            Drawing::Maintenance(change) => {
                if self.job.is_some() {
                    return Err(DrawingMessage::Busy.text(language));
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
            Drawing::Print { path, theme } => self.print(path, theme, language)?,
            Drawing::Poll => self.poll(language)?,
            Drawing::Open(path) => {
                let path = PathBuf::from(path);
                self.start(language, FileStatus::Opening, move || {
                    DocumentFile::open(&path)
                })?;
            }
            Drawing::Save(destination) => self.save(language, destination)?,
            Drawing::New => {
                if self.job.is_some() {
                    return Err(DrawingMessage::Saving.text(language));
                }
                let mut next = Self::blank()?;
                next.ledger = self.ledger.take();
                *self = next;
            }
            Drawing::Undo => {
                self.session = self
                    .session
                    .undo()
                    .ok_or(DrawingMessage::NoUndo.text(language))?
            }
            Drawing::Redo => {
                self.session = self
                    .session
                    .redo()
                    .ok_or(DrawingMessage::NoRedo.text(language))?
            }
            Drawing::Edit(edit) => {
                self.session = self.session.apply(edit).map_err(|e| reason(language, e))?
            }
        }
        Ok(self.sheet())
    }
    fn print(
        &self,
        path: &str,
        theme: flow_view::Theme,
        language: flow_view::Language,
    ) -> Result<(), &'static str> {
        if self.job.is_some() {
            return Err(DrawingMessage::Busy.text(language));
        }
        let html = flow_view::print_preview(&self.sheet(), theme, language)?;
        flow_storage::create_preview(&PathBuf::from(path), &html).map_err(|e| match e {
            FileFailure::Extension => language.preview_path_error(),
            FileFailure::Write => language.preview_write_error(),
            FileFailure::Read
            | FileFailure::Verify
            | FileFailure::OriginalProtected
            | FileFailure::Format(_)
            | FileFailure::Conflict => file_error(language, e),
        })
    }
    fn save(&mut self, language: Language, destination: Option<&str>) -> Result<(), &'static str> {
        if destination.is_none()
            && let Some(Edition::Draft(id)) = self.edition
        {
            return self.save_draft(id);
        }
        let p = self.session.process().clone();
        if p.is_review_only() {
            return Err(DrawingMessage::ReadSave.text(language));
        }
        if let Some(name) = destination {
            let path = PathBuf::from(name);
            self.start(language, FileStatus::Saving, move || {
                DocumentFile::create(&path, &p)
            })
        } else {
            let file = self
                .file
                .clone()
                .ok_or(DrawingMessage::ChoosePath.text(language))?;
            if file.access() != DocumentAccess::Native {
                return Err(file_error(language, FileFailure::OriginalProtected));
            }
            self.start(language, FileStatus::Saving, move || file.replace(&p))
        }
    }
    fn start(
        &mut self,
        language: Language,
        status: FileStatus,
        task: impl FnOnce() -> Result<DocumentFile, FileFailure> + Send + 'static,
    ) -> Result<(), &'static str> {
        if self.job.is_some() {
            return Err(DrawingMessage::Busy.text(language));
        }
        let job = Builder::new()
            .spawn(task)
            .map_err(|_| DrawingMessage::StartFailed.text(language))?;
        self.job = Some((status, job));
        Ok(())
    }
    fn poll(&mut self, language: Language) -> Result<(), &'static str> {
        if let Some((status, job)) = self.job.take_if(|(_, job)| job.is_finished()) {
            self.finish(language, status, job)?;
        }
        Ok(())
    }
    fn finish(
        &mut self,
        language: Language,
        status: FileStatus,
        job: Job,
    ) -> Result<(), &'static str> {
        let saved = job
            .join()
            .map_err(|_| DrawingMessage::Interrupted.text(language))?
            .map_err(|e| file_error(language, e))?;
        self.accept(language, status, saved)
    }
    fn accept(
        &mut self,
        language: Language,
        status: FileStatus,
        saved: DocumentFile,
    ) -> Result<(), &'static str> {
        if status == FileStatus::Opening {
            let process = saved.process().clone();
            self.session = match saved.access() {
                DocumentAccess::ReadOnly(_) => EditSession::inspect(process),
                DocumentAccess::Native | DocumentAccess::Import => EditSession::resume(process)
                    .ok_or(DrawingMessage::NotEditable.text(language))?,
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

fn source_notice(access: DocumentAccess) -> Option<ExternalNotice> {
    Some(match access {
        DocumentAccess::Native => return None,
        DocumentAccess::Import => ExternalNotice::SaveCopy,
        DocumentAccess::ReadOnly(limit) => match limit {
            ImportLimit::Attribute => ExternalNotice::Attribute,
            ImportLimit::Structure => ExternalNotice::Structure,
            ImportLimit::Extension => ExternalNotice::Extension,
            ImportLimit::Diagram => ExternalNotice::Diagram,
            ImportLimit::Annotation => ExternalNotice::Annotation,
            ImportLimit::Version => ExternalNotice::Version,
            ImportLimit::EditRules => ExternalNotice::EditRules,
        },
    })
}

fn file_error(language: Language, error: FileFailure) -> &'static str {
    use flow_storage::BpmnFailure;
    match error {
        FileFailure::Read => DrawingMessage::ReadFile.text(language),
        FileFailure::Write => DrawingMessage::WriteFile.text(language),
        FileFailure::Extension => DrawingMessage::Extension.text(language),
        FileFailure::Conflict => DrawingMessage::Conflict.text(language),
        FileFailure::OriginalProtected => DrawingMessage::Protected.text(language),
        FileFailure::Format(BpmnFailure::Xml(e)) => crate::xml_reason(language, e.reason()),
        FileFailure::Format(BpmnFailure::MissingDiagram) => {
            DrawingMessage::MissingDiagram.text(language)
        }
        FileFailure::Format(BpmnFailure::UnsupportedFormat) => {
            DrawingMessage::Unsupported.text(language)
        }
        FileFailure::Format(BpmnFailure::ReviewOnly) => DrawingMessage::ReadSave.text(language),
        FileFailure::Format(BpmnFailure::TooLarge) => DrawingMessage::TooLarge.text(language),
        FileFailure::Format(
            BpmnFailure::InvalidText
            | BpmnFailure::InvalidId
            | BpmnFailure::Edit(_)
            | BpmnFailure::RoundTripMismatch,
        ) => DrawingMessage::UnsupportedSave.text(language),
        FileFailure::Verify => DrawingMessage::Verify.text(language),
    }
}

#[test]
fn external_projection_rejects_changes_and_all_save_routes() -> Result<(), &'static str> {
    let mut w = Workspace::blank()?;
    let path = PathBuf::from("../flow_storage/fixtures/external-custom.bpmn");
    let file = DocumentFile::open(&path).map_err(|e| file_error(Language::Ja, e))?;
    assert_eq!(
        file.access(),
        DocumentAccess::ReadOnly(ImportLimit::Attribute)
    );
    w.accept(Language::Ja, FileStatus::Opening, file)?;
    let initial = w.session.clone();
    assert!(
        w.apply(
            Language::Ja,
            Drawing::Edit(flow_edit::Edit::Remove(initial.process().nodes()[0].id()))
        )
        .is_err()
    );
    assert!(w.apply(Language::Ja, Drawing::Save(None)).is_err());
    assert!(
        w.apply(Language::Ja, Drawing::Save(Some("blocked.bpmn")))
            .is_err()
    );
    assert!(w.job.is_none() && !w.dirty());
    assert_eq!(w.session, initial);
    w.apply(Language::Ja, Drawing::New)?;
    assert!(!w.session.process().is_review_only());
    Ok(())
}

#[test]
fn imported_diagram_cannot_overwrite_original_and_bad_open_keeps_history()
-> Result<(), &'static str> {
    let mut w = Workspace::blank()?;
    let file = DocumentFile::open(&PathBuf::from("../flow_storage/fixtures/approval-old.bpmn"))
        .map_err(|e| file_error(Language::Ja, e))?;
    w.accept(Language::Ja, FileStatus::Opening, file)?;
    assert!(w.apply(Language::Ja, Drawing::Save(None)).is_err());
    let id = w.session.process().nodes()[0].id().clone();
    w.apply(
        Language::Ja,
        Drawing::Edit(flow_edit::Edit::Rename {
            id: &id,
            name: Some("申請書作成"),
        }),
    )?;
    let initial = w.session.clone();
    w.apply(
        Language::Ja,
        Drawing::Open("../flow_storage/fixtures/duplicate-task.bpmn"),
    )?;
    let (status, job) = w.job.take().ok_or("読込が開始されていません")?;
    assert!(matches!(w.finish(Language::Ja,status,job),Err(s) if s.contains("重複")));
    assert_eq!(w.session, initial);
    w.apply(Language::Ja, Drawing::Undo)?;
    assert!(!w.dirty());
    Ok(())
}

#[test]
fn file_diagnostic_uses_the_language_at_completion() -> Result<(), &'static str> {
    let mut w = Workspace::blank()?;
    let before = w.session.clone();
    w.apply(
        Language::Ja,
        Drawing::Open("../flow_storage/fixtures/duplicate-task.bpmn"),
    )?;
    let (status, job) = w.job.take().ok_or("読込が開始されていません")?;
    assert_eq!(
        w.finish(Language::En, status, job),
        Err("Duplicate element ID")
    );
    assert_eq!(w.session, before);
    assert!(!w.dirty());
    Ok(())
}

#[test]
fn edit_and_file_diagnostics_follow_each_request() -> Result<(), &'static str> {
    let mut w = Workspace::blank()?;
    assert!(matches!(
        w.apply(Language::Fr, Drawing::Undo),
        Err("Aucune opération à annuler")
    ));
    assert!(matches!(
        w.apply(Language::En, Drawing::Save(None)),
        Err("Choose where to save")
    ));
    assert_eq!(
        reason(Language::En, flow_edit::EditRejection::EmptyName),
        "Enter a task name"
    );
    assert_eq!(
        file_error(Language::En, FileFailure::Conflict),
        "File exists or has changed. Save under a new name."
    );
    assert!(w.job.is_none() && !w.dirty());
    Ok(())
}

#[test]
fn store_management_keeps_orphaned_declarations_dirty() -> Result<(), &'static str> {
    use flow_edit::Edit;
    let mut w = Workspace::blank()?;
    w.apply(
        Language::Ja,
        Drawing::Edit(Edit::PlaceStore {
            name: None,
            x: 40.,
            y: 50.,
        }),
    )?;
    let id = w.session.process().data()[0].id().clone();
    w.apply(
        Language::Ja,
        Drawing::Edit(Edit::CreateStore {
            id: &id,
            name: "在庫",
        }),
    )?;
    w.apply(Language::Ja, Drawing::Edit(Edit::Remove(&id)))?;
    assert!(!w.session.process().has_drawing() && w.dirty());
    let key = w
        .session
        .process()
        .store_ids()
        .next()
        .ok_or("store")?
        .clone();
    w.apply(Language::Ja, Drawing::Edit(Edit::RemoveStore(&key)))?;
    assert!(!w.dirty());
    w.apply(Language::Ja, Drawing::Undo)?;
    assert!(w.dirty());
    Ok(())
}

#[test]
fn data_tool_alone_is_an_unsaved_drawing() -> Result<(), &'static str> {
    let mut workspace = Workspace::blank()?;
    let placement = flow_edit::DataPlacement {
        name: Some("確認書"),
        state: None,
        collection: false,
        x: 60.,
        y: 40.,
    };
    workspace.apply(
        Language::Ja,
        Drawing::Edit(flow_edit::Edit::PlaceData(placement)),
    )?;
    assert!(workspace.dirty());
    workspace.apply(Language::Ja, Drawing::Undo)?;
    assert!(!workspace.dirty());
    workspace.apply(Language::Ja, Drawing::Redo)?;
    assert!(workspace.dirty());
    let id = workspace.session.process().data()[1].id().clone();
    workspace.apply(Language::Ja, Drawing::Edit(flow_edit::Edit::Remove(&id)))?;
    assert!(!workspace.dirty());
    Ok(())
}

#[test]
fn late_save_does_not_mark_a_newer_edit_clean() -> Result<(), &'static str> {
    let mut workspace = Workspace::blank()?;
    let load = || {
        DocumentFile::open(&PathBuf::from("../flow_storage/fixtures/draft-v1.bpmn"))
            .map_err(|e| file_error(Language::Ja, e))
    };
    workspace.accept(Language::Ja, FileStatus::Opening, load()?)?;
    assert!(!workspace.dirty());
    let id = workspace.session.process().nodes()[1].id().clone();
    workspace.apply(
        Language::Ja,
        Drawing::Edit(flow_edit::Edit::Rename {
            id: &id,
            name: Some("承認"),
        }),
    )?;
    workspace.accept(Language::Ja, FileStatus::Saving, load()?)?;
    assert!(workspace.dirty());
    workspace.apply(Language::Ja, Drawing::Undo)?;
    assert!(!workspace.dirty());
    workspace.apply(Language::Ja, Drawing::Redo)?;
    assert!(workspace.dirty());
    Ok(())
}

#[test]
fn rejection_preserves_history_and_new_starts_blank() -> Result<(), &'static str> {
    let mut w = Workspace::blank()?;
    w.session = w
        .session
        .place_task("申請", 40., 50.)
        .map_err(|e| reason(Language::Ja, e))?;
    let id = w.session.process().nodes()[0].id().clone();
    let rename = |name| Drawing::Edit(flow_edit::Edit::Rename { id: &id, name });
    w.apply(Language::Ja, rename(Some("購買申請")))?;
    w.apply(Language::Ja, Drawing::Undo)?;
    assert!(w.apply(Language::Ja, rename(None)).is_err());
    assert_eq!(w.session.process().nodes()[0].name(), Some("申請"));
    w.apply(Language::Ja, Drawing::Redo)?;
    assert_eq!(w.session.process().nodes()[0].name(), Some("購買申請"));
    w.apply(Language::Ja, Drawing::New)?;
    assert!(w.session.process().nodes().is_empty() && !w.session.can_undo());
    Ok(())
}

#[test]
fn print_failure_leaves_history_and_source_untouched() -> Result<(), &'static str> {
    let mut w = Workspace::blank()?;
    let path = PathBuf::from("../flow_storage/fixtures/draft-v1.bpmn");
    w.accept(
        Language::Ja,
        FileStatus::Opening,
        DocumentFile::open(&path).map_err(|e| file_error(Language::Ja, e))?,
    )?;
    w.apply(
        Language::Ja,
        Drawing::Edit(flow_edit::Edit::AddLane("受付")),
    )?;
    w.apply(
        Language::Ja,
        Drawing::Edit(flow_edit::Edit::AddLane("確認")),
    )?;
    w.apply(Language::Ja, Drawing::Undo)?;
    let before = w.session.clone();
    let original = w.file.clone();
    assert!(matches!(
        w.apply(
            Language::En,
            Drawing::Print {
                path: "invalid.bpmn",
                theme: flow_view::Theme::NAVY,
            }
        ),
        Err("Choose a new .html file")
    ));
    assert!(w.job.is_none() && w.dirty() && w.session.can_redo() && w.session.can_undo());
    assert_eq!(w.session, before);
    assert_eq!(
        w.file.as_ref().map(|f| f.path()),
        original.as_ref().map(|f| f.path())
    );
    Ok(())
}
