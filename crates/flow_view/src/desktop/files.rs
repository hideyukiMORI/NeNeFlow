use super::Desktop;
use crate::{
    Drawing, FileStatus,
    action::Action,
    select::{destination, select},
    tool::Tool,
};
use winsafe as w;

#[derive(Clone, Copy)]
pub(super) enum AfterSave {
    Stay,
    New,
    Open,
    Close,
}

impl Desktop {
    pub(super) fn save_before(&self, tool: Option<Tool>) -> w::AnyResult<()> {
        let next = if tool == Some(Tool::New) {
            AfterSave::New
        } else if tool == Some(Tool::Open) {
            AfterSave::Open
        } else {
            AfterSave::Close
        };
        self.file_action(Tool::Save, next)
    }

    pub(super) fn file_action(&self, tool: Tool, next: AfterSave) -> w::AnyResult<()> {
        let need_path = {
            let state = self.state.borrow();
            let Some(e) = state.editor.as_ref() else {
                return Ok(());
            };
            if e.sheet.status != FileStatus::Idle || !e.available(tool) {
                return Ok(());
            }
            (e.sheet.file.is_none() && e.sheet.edition.is_none())
                || e.sheet.external_notice.is_some()
                || tool == Tool::SaveAs
        };
        let t = self.state.borrow().text();
        let choice = if tool == Tool::Open {
            select(&self.window, t)
        } else if need_path {
            destination(&self.window, t)
        } else {
            Ok(None)
        };
        let mut state = self.state.borrow_mut();
        let Some(e) = state.editor.as_mut() else {
            return Ok(());
        };
        e.active = true;
        e.cancel();
        let request = match &choice {
            Ok(Some(path)) if tool == Tool::Open => Some(Drawing::Open(path)),
            Ok(Some(path)) => Some(Drawing::Save(Some(path))),
            Ok(None) if tool != Tool::Open && !need_path => Some(Drawing::Save(None)),
            Ok(None) => {
                e.notice = e.text().file_canceled;
                None
            }
            Err(_) => {
                e.notice = e.text().file_unavailable;
                None
            }
        };
        if let Some(command) = request
            && e.apply(command)
        {
            if e.sheet.status == FileStatus::Idle {
                e.notice = "下書きを保存しました。現行版は変更していません";
                self.after_save.set(AfterSave::Stay);
                state.focus = Action::Draw(Tool::Canvas);
                self.changed.set(true);
                drop(state);
                return self.after_file(next);
            }
            self.after_save.set(next);
        }
        state.focus = Action::Draw(Tool::Canvas);
        self.changed.set(true);
        self.redraw()
    }

    pub(super) fn poll_file(&self) -> w::AnyResult<()> {
        let mut state = self.state.borrow_mut();
        let size = (state.width, state.height);
        let Some(e) = state.drawing() else {
            return Ok(());
        };
        let status = e.sheet.status;
        if status == FileStatus::Idle {
            return Ok(());
        }
        let mut next = AfterSave::Stay;
        match (e.dispatch)(e.language, Drawing::Poll) {
            Ok(sheet) if sheet.status != FileStatus::Idle => return Ok(()),
            Ok(sheet) => {
                e.present_sheet(sheet, status == FileStatus::Opening);
                if status == FileStatus::Opening {
                    e.cancel();
                    e.selected = None;
                    e.view.fit(&e.sheet.process, size);
                    e.cursor = (218, 240);
                    if e.sheet.external_notice.is_none() {
                        e.notice = e.text().opened;
                    }
                } else if e.sheet.dirty {
                    e.notice = e.text().save_again;
                } else {
                    e.notice = e.text().saved;
                    next = self.after_save.get();
                }
            }
            Err(message) => {
                e.sheet.status = FileStatus::Idle;
                e.notice = message;
            }
        }
        self.after_save.set(AfterSave::Stay);
        self.changed.set(true);
        drop(state);
        self.after_file(next)
    }
    fn after_file(&self, next: AfterSave) -> w::AnyResult<()> {
        match next {
            AfterSave::Stay => self.redraw(),
            AfterSave::Open => self.file_action(Tool::Open, AfterSave::Stay),
            AfterSave::New => self.finish_tool(Tool::New, None),
            AfterSave::Close => self.close_editor(),
        }
    }
}
