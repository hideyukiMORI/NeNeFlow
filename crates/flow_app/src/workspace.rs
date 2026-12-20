use crate::drawing::reason;
use flow_edit::EditSession;
use flow_storage::{DocumentFile, FileFailure};
use flow_view::{Drawing, FileStatus, Sheet};
use std::path::PathBuf;
use std::thread::{Builder, JoinHandle};

type Job = JoinHandle<Result<DocumentFile, FileFailure>>;

pub(super) struct Workspace {
    session: EditSession,
    file: Option<alloc::sync::Arc<DocumentFile>>,
    job: Option<(FileStatus, Job)>,
}
impl Workspace {
    pub(super) fn blank() -> Result<Self, &'static str> {
        Ok(Self {
            session: EditSession::blank().map_err(reason)?,
            file: None,
            job: None,
        })
    }
    fn dirty(&self) -> bool {
        self.file.as_ref().map_or_else(
            || !self.session.process().nodes().is_empty(),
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
        Sheet::new(
            self.session.process().clone(),
            self.session.can_undo(),
            self.session.can_redo(),
        )
        .with_file(name, self.dirty(), status)
    }
    pub(super) fn apply(&mut self, request: Drawing<'_>) -> Result<Sheet, &'static str> {
        if matches!(self.job, Some((FileStatus::Opening, _))) && !matches!(request, Drawing::Poll) {
            return Err("開いています");
        }
        match request {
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
                *self = Self::blank()?;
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
    fn save(&mut self, destination: Option<&str>) -> Result<(), &'static str> {
        let p = self.session.process().clone();
        if let Some(name) = destination {
            let path = PathBuf::from(name);
            self.start(FileStatus::Saving, move || DocumentFile::create(&path, &p))
        } else {
            let file = self.file.clone().ok_or("保存先を選んでください")?;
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
            let saved = job
                .join()
                .map_err(|_| "ファイル処理が中断されました")?
                .map_err(file_error)?;
            self.accept(status, saved)?;
        }
        Ok(())
    }
    fn accept(&mut self, status: FileStatus, saved: DocumentFile) -> Result<(), &'static str> {
        if status == FileStatus::Opening {
            self.session =
                EditSession::resume(saved.process().clone()).ok_or("編集対象外のファイルです")?;
        }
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

fn file_error(error: FileFailure) -> &'static str {
    match error {
        FileFailure::Read => "ファイルを読めません。場所とアクセス権を確認してください",
        FileFailure::Write => "書き込めません。別の名前やフォルダーで保存してください",
        FileFailure::Extension => "保存先の拡張子は .bpmn を指定してください",
        FileFailure::Conflict => "保存先が既に存在するか、変更されています。別名で保存してください",
        FileFailure::Format(_) => "この図は Flow の保存形式で扱えません。内容を確認してください",
        FileFailure::Verify => "保存データの照合に失敗しました。原本は変更していません",
    }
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
