use super::Desktop;
use crate::guide_tool::GuideTool as G;
use crate::{action::Action, modal::Modal, tool::Tool};
use alloc::rc::Rc;
use winsafe::{self as w, prelude::*};

impl Desktop {
    pub(super) fn bind_editor(self: &Rc<Self>) {
        let ui = self.clone();
        self.window.on().wm_close(move || ui.close_editor());
        let ui = self.clone();
        self.window.on().wm_kill_focus(move |_| {
            ui.state.borrow_mut().pressed = None;
            if let Some(editor) = ui.state.borrow_mut().drawing() {
                editor.drag = None;
                editor.source = None;
            }
            ui.redraw()
        });
    }

    pub(super) fn draw_action(&self, tool: Tool) -> w::AnyResult<()> {
        let (prompt, question) = {
            let mut state = self.state.borrow_mut();
            let Some(editor) = state.drawing() else {
                return Ok(());
            };
            if !editor.available(tool) {
                return self.redraw();
            }
            (editor.prompt(tool), editor.confirm(tool))
        };
        let previous = self.state.borrow().focus;
        if self.needs_list(tool) {
            let modal = self.list_modal(tool, previous)?;
            return self.open_modal(modal);
        }
        self.draw_prompt(tool, prompt, question)
    }
    fn needs_list(&self, tool: Tool) -> bool {
        self.state.borrow().editor.as_ref().is_some_and(|e| {
            e.call_list(tool) || matches!(tool, Tool::Events | Tool::Message | Tool::Items)
        }) || matches!(
            tool,
            Tool::StoreTarget | Tool::ManageStores | Tool::Parameters | Tool::Definition
        )
    }
    fn draw_prompt(
        &self,
        tool: Tool,
        prompt: Option<(&'static str, alloc::string::String)>,
        question: Option<alloc::string::String>,
    ) -> w::AnyResult<()> {
        let previous = self.state.borrow().focus;
        if tool == Tool::Language {
            return self.open_modal(Modal::languages(previous));
        }
        if let Some(text) = question {
            let t = self.state.borrow().text();
            return self.open_modal(Modal::confirm(Some(tool), text, previous, t));
        }
        if let Some((title, initial)) = prompt {
            let mut modal = Modal::edit(tool, title, initial, previous);
            if let Some(input) = &mut modal.input {
                input.multiline = self
                    .state
                    .borrow()
                    .editor
                    .as_ref()
                    .is_some_and(|editor| editor.note_input(tool));
            }
            if tool == Tool::Book(crate::book_tool::BookTool::Publish)
                && let Some(editor) = self.state.borrow().editor.as_ref()
                && let Some(item) = editor.library.chosen(&editor.sheet)
            {
                modal.message = alloc::format!(
                    "業務 {:04}　保存した下書きを第{}版にします",
                    item.id().number(),
                    item.revision().number() + 1
                );
            }
            if tool == Tool::Book(crate::book_tool::BookTool::Record)
                && let Some(editor) = self.state.borrow().editor.as_ref()
                && let Some(item) = editor.library.chosen(&editor.sheet)
            {
                modal.message = alloc::format!(
                    "業務 {:04}　 第{}版　 {}",
                    item.id().number(),
                    item.revision().number(),
                    item.name()
                );
            }
            return self.open_modal(modal);
        }
        self.finish_tool(tool, None)
    }
    pub(super) fn finish_tool(&self, tool: Tool, value: Option<&str>) -> w::AnyResult<()> {
        if let Tool::Guide(g @ (G::Open | G::Read)) = tool {
            return self.open_manual(g);
        }
        if tool == Tool::Print {
            return self.print();
        }
        if matches!(tool, Tool::Save | Tool::Open | Tool::SaveAs) {
            return self.file_action(tool, super::files::AfterSave::Stay);
        }
        use crate::book_tool::BookTool as B;
        if let Tool::Book(b @ (B::Backup | B::Recover)) = tool {
            return self.archive(b);
        }
        let choice = match self.choose_link(tool) {
            Ok(path) => path,
            Err(_) => {
                if let Some(e) = self.state.borrow_mut().drawing() {
                    e.notice = "ファイルの場所を選択できません";
                }
                self.changed.set(true);
                return self.redraw();
            }
        };
        let mut state = self.state.borrow_mut();
        let size = (state.width, state.height);
        if let Some(editor) = state.drawing() {
            let intent = editor.activate(tool, size, choice.as_deref().or(value));
            state.focus = if editor.guides.open {
                editor.guide_focus()
            } else if editor.library.open {
                editor.book_focus()
            } else if editor.active {
                Action::Draw(Tool::Canvas)
            } else {
                Action::Old
            };
            if let Some(message) = intent.and_then(&self.dispatch) {
                state.present(message);
            }
        }
        if tool == Tool::Book(B::Compare)
            && let Some(message) = state.compare_versions().and_then(&self.dispatch)
        {
            state.present(message);
        }
        drop(state);
        self.changed.set(true);
        self.redraw()
    }

    fn archive(&self, tool: crate::book_tool::BookTool) -> w::AnyResult<()> {
        use crate::{BookCommand, book_tool::BookTool as B, select};
        let paths = if tool == B::Backup {
            select::backup(&self.window).map(|p| p.map(|dest| (None, dest)))
        } else {
            select::recover(&self.window).map(|p| p.map(|(src, dest)| (Some(src), dest)))
        };
        let mut state = self.state.borrow_mut();
        if let Some(e) = state.drawing().filter(|e| e.available(Tool::Book(tool))) {
            match paths {
                Err(_) => e.notice = "ファイルの場所を選択できません",
                Ok(None) => e.notice = "キャンセルしました。台帳は変更していません",
                Ok(Some((Some(source), dest))) => e.archive(BookCommand::Recover(&source, &dest)),
                Ok(Some((None, dest))) => e.archive(BookCommand::Backup(&dest)),
            }
            state.focus = e.book_focus();
        }
        drop(state);
        self.changed.set(true);
        self.redraw()
    }
    fn choose_link(&self, tool: Tool) -> w::AnyResult<Option<alloc::string::String>> {
        use crate::book_tool::BookTool as B;
        if tool == Tool::Guide(G::Attach) {
            return crate::select::manual(&self.window);
        }
        if matches!(tool, Tool::Book(B::Create | B::Open)) {
            return crate::select::book(&self.window, tool == Tool::Book(B::Create));
        }
        Ok(None)
    }
    fn open_manual(&self, tool: G) -> w::AnyResult<()> {
        let path = self
            .state
            .borrow_mut()
            .drawing()
            .and_then(|e| e.manual(tool));
        if let Some(path) = path
            && self
                .window
                .hwnd()
                .ShellExecute("open", &path, None, None, w::co::SW::SHOWNORMAL)
                .is_err()
            && let Some(e) = self.state.borrow_mut().drawing()
        {
            e.notice = "手順書を開けません。既定のアプリと参照先を確認してください";
        }
        self.changed.set(true);
        self.redraw()
    }
    fn print(&self) -> w::AnyResult<()> {
        let t = self.state.borrow().text();
        let notice = match crate::select::print_path(&self.window, t) {
            Err(_) => t.printing.pick_failed,
            Ok(None) => t.printing.canceled,
            Ok(Some(path)) => self.open_preview(&path),
        };
        let mut state = self.state.borrow_mut();
        if let Some(editor) = state.drawing() {
            editor.notice = notice;
        }
        drop(state);
        self.changed.set(true);
        self.redraw()
    }
    fn open_preview(&self, path: &str) -> &'static str {
        let t = &self.state.borrow().text().printing;
        {
            let state = self.state.borrow();
            let Some(e) = state.editor.as_ref().filter(|e| e.available(Tool::Print)) else {
                return t.unavailable;
            };
            if let Err(reason) = (e.dispatch)(
                e.language,
                crate::Drawing::Print {
                    path,
                    theme: state.theme,
                },
            ) {
                return reason;
            }
        }
        if self
            .window
            .hwnd()
            .ShellExecute("open", path, None, None, w::co::SW::SHOWNORMAL)
            .is_err()
        {
            t.open_html
        } else {
            t.ready
        }
    }
    pub(super) fn canvas_down(&self, p: (i32, i32)) -> bool {
        let mut state = self.state.borrow_mut();
        if !state.enabled(Action::Draw(Tool::Canvas))
            || state.hit(p.0, p.1) != Some(Action::Draw(Tool::Canvas))
        {
            return false;
        }
        if let Some(editor) = state.drawing() {
            editor.press(p);
            state.focus = Action::Draw(Tool::Canvas);
            return true;
        }
        false
    }
    fn pick_label(&self, editor: &mut crate::editor::Editor, clip: [i32; 4]) -> bool {
        if editor.tool != Tool::Select {
            return false;
        }
        let surface = self.surface.borrow();
        let Some(surface) = surface.as_ref() else {
            return false;
        };
        let Ok(Some(id)) = surface.label_hit(editor, clip) else {
            return false;
        };
        editor.pick(Some(id));
        true
    }
    pub(super) fn canvas_up(&self, p: (i32, i32), keys: w::co::MK) -> Option<Action> {
        let mut state = self.state.borrow_mut();
        let on_canvas = state.hit(p.0, p.1) == Some(Action::Draw(Tool::Canvas));
        let clip = Tool::Canvas.bounds(state.width, state.height);
        if let Some(editor) = state.drawing()
            && editor.drag.is_some()
        {
            editor.free_move = keys.has(w::co::MK::SHIFT);
            self.changed.set(true);
            if on_canvas && editor.release(p) && !self.pick_label(editor, clip) {
                return Some(Action::Draw(Tool::Canvas));
            }
            editor.drag = None;
            return None;
        }
        if on_canvas
            && let Some(Action::Draw(tool)) = state.pressed.take()
            && tool.placing()
            && let Some(editor) = state.drawing()
        {
            editor.free_move = keys.has(w::co::MK::SHIFT);
            editor.cancel();
            editor.tool = tool;
            editor.cursor = p;
            return Some(Action::Draw(Tool::Canvas));
        }
        state.release(p.0, p.1)
    }
    fn list_modal(&self, tool: Tool, previous: Action) -> w::AnyResult<Modal> {
        let modal = self
            .state
            .borrow()
            .editor
            .as_ref()
            .and_then(|e| {
                if tool == Tool::Events {
                    Some(crate::event_picker::EventPicker::modal(e, previous))
                } else if tool == Tool::Items {
                    Some(crate::item_picker::ItemPicker::modal(e, previous))
                } else if tool == Tool::Message {
                    crate::message_picker::MessagePicker::modal(e, previous)
                } else if e.call_list(tool) {
                    Some(crate::call_picker::CallPicker::modal(e, tool, previous))
                } else if tool == Tool::Definition {
                    Modal::definition(e, previous)
                } else if tool == Tool::Parameters {
                    Modal::parameter_list(e, previous)
                } else if tool == Tool::ManageStores {
                    Modal::store_manager(e, previous)
                } else {
                    Modal::store_list(e, previous)
                }
            })
            .ok_or("missing list")?;
        Ok(modal)
    }
}
