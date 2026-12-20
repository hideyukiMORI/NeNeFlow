use super::Desktop;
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
        if let Some(text) = question {
            return self.open_modal(Modal::confirm(Some(tool), text, previous));
        }
        if let Some((title, initial)) = prompt {
            return self.open_modal(Modal::edit(tool, title, initial, previous));
        }
        self.finish_tool(tool, None)
    }
    pub(super) fn finish_tool(&self, tool: Tool, value: Option<&str>) -> w::AnyResult<()> {
        if matches!(tool, Tool::Save | Tool::Open | Tool::SaveAs) {
            return self.file_action(tool, super::files::AfterSave::Stay);
        }
        let mut state = self.state.borrow_mut();
        let size = (state.width, state.height);
        if let Some(editor) = state.drawing() {
            editor.activate(tool, size, value);
            state.focus = if editor.active {
                Action::Draw(Tool::Canvas)
            } else {
                Action::Old
            };
        }
        drop(state);
        self.changed.set(true);
        self.redraw()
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
    pub(super) fn canvas_up(&self, p: (i32, i32)) -> Option<Action> {
        let mut state = self.state.borrow_mut();
        let on_canvas = state.hit(p.0, p.1) == Some(Action::Draw(Tool::Canvas));
        if let Some(editor) = state.drawing()
            && editor.drag.is_some()
        {
            self.changed.set(true);
            if on_canvas && editor.release(p) {
                return Some(Action::Draw(Tool::Canvas));
            }
            editor.drag = None;
            return None;
        }
        if on_canvas
            && let Some(Action::Draw(Tool::Place(kind))) = state.pressed.take()
            && let Some(editor) = state.drawing()
        {
            editor.tool = Tool::Place(kind);
            editor.cursor = p;
            return Some(Action::Draw(Tool::Canvas));
        }
        state.release(p.0, p.1)
    }
}
