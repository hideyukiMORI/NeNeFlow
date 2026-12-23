use super::Desktop;
use crate::tool::Tool;
use crate::{action::Action, modal::Modal};
use alloc::rc::Rc;
use winsafe::{
    self as w,
    co::{VK, WM},
    prelude::*,
};

impl Desktop {
    pub(super) fn bind_modal(self: &Rc<Self>) {
        let ui = self.clone();
        self.window.on().wm(WM::CHAR, move |event| {
            let mut state = ui.state.borrow_mut();
            if state.preview.is_some() {
                if let Some(ch) = char::from_u32(event.wparam as u32) {
                    state.type_search(ch);
                    ui.changed.set(true);
                    drop(state);
                    ui.redraw()?;
                }
                return Ok(0);
            }
            if state.focus == Action::Field
                && let Some(input) = state.modal.as_mut().and_then(|m| m.input.as_mut())
            {
                input.character(event.wparam as u16);
                ui.changed.set(true);
                ui.redraw()?;
            }
            Ok(0)
        });
    }
    pub(super) fn close_editor(&self) -> w::AnyResult<()> {
        if self.state.borrow().modal.is_some() {
            return self.modal_action(Action::Dismiss);
        }
        if self.state.borrow().preview.is_some() {
            self.act(Some(Action::Back))?;
        }
        if self
            .state
            .borrow()
            .editor
            .as_ref()
            .is_some_and(|e| e.library.open && e.sheet.dirty)
        {
            self.finish_tool(
                crate::tool::Tool::Book(crate::book_tool::BookTool::Back),
                None,
            )?;
        }
        let state = self.state.borrow();
        if state
            .editor
            .as_ref()
            .is_some_and(|e| e.sheet.status != crate::FileStatus::Idle)
        {
            return Ok(());
        }
        if state.editor.as_ref().is_some_and(|e| e.sheet.dirty) {
            let modal = Modal::confirm(
                None,
                state.text().save_close.into(),
                state.focus,
                state.text(),
            );
            drop(state);
            self.open_modal(modal)
        } else {
            drop(state);
            self.window.hwnd().DestroyWindow()?;
            Ok(())
        }
    }
    pub(super) fn open_modal(&self, modal: Modal) -> w::AnyResult<()> {
        let mut state = self.state.borrow_mut();
        state.focus = if let Some(p) = modal.object_list() {
            p.cursor.focus()
        } else if let Some(p) = modal.panel() {
            p.focus()
        } else if modal.stores.is_some()
            || modal.target_list().is_some()
            || modal.choosing_boolean()
        {
            Action::Accept
        } else if modal.is_language() {
            Action::Draw(Tool::Choose(
                state.editor.as_ref().ok_or("missing editor")?.language,
            ))
        } else if modal.input.is_some() {
            Action::Field
        } else {
            Action::Dismiss
        };
        state.pressed = None;
        state.hover = None;
        state.modal = Some(modal);
        self.changed.set(true);
        self.redraw()
    }
    pub(super) fn modal_action(&self, action: Action) -> w::AnyResult<()> {
        let mut state = self.state.borrow_mut();
        if !state.enabled(action) {
            return Ok(());
        }
        state.hover = None;
        self.changed.set(true);
        if let Action::BooleanChoice(value) = action
            && let Some(m) = state.modal.as_mut()
        {
            m.choice = value;
            state.focus = Action::Accept;
            drop(state);
            return self.redraw();
        }
        if matches!(action, Action::ListRow(_) | Action::ListPage(_))
            && let Some(picker) = state.modal.as_mut().and_then(Modal::choice_cursor)
        {
            picker.select(action);
            state.focus = Action::Accept;
            drop(state);
            return self.redraw();
        }
        if let Some(next) = state
            .modal
            .as_ref()
            .and_then(|m| m.store_prompt(action, state.text()))
        {
            drop(state);
            return self.open_modal(next);
        }
        if action == Action::Field {
            state.focus = action;
            return self.redraw();
        }
        if action == Action::Accept && state.modal.as_mut().is_some_and(Modal::keep_input) {
            state.focus = Action::Field;
            drop(state);
            return self.redraw();
        }
        if state.target_action(action)
            || state.object_action(action)
            || state.parameter_action(action)
        {
            drop(state);
            return self.redraw();
        }
        drop(state);
        self.finish_modal_action(action)
    }
    fn finish_modal_action(&self, action: Action) -> w::AnyResult<()> {
        let mut state = self.state.borrow_mut();
        if let Action::Draw(Tool::Choose(lang)) = action {
            state.focus = action;
            if let Some(message) = (self.dispatch)(crate::Intent::SaveLanguage(lang)) {
                state.present(message);
            }
            let applied = state.modal.is_none();
            drop(state);
            if applied {
                self.update_title()?;
            }
            return self.redraw();
        }
        let Some(modal) = state.modal.take() else {
            return Ok(());
        };
        state.focus = modal.previous;
        if modal.setting.is_some() {
            state.finish_store_setting(modal, action);
            drop(state);
            return self.redraw();
        }
        if modal.is_language() {
            return self.redraw();
        }
        if action == Action::Dismiss {
            if modal.tool != Some(crate::tool::Tool::Spacing)
                && let Some(editor) = state.drawing()
            {
                editor.cancel();
            }
            return self.redraw();
        }
        if action == Action::Keep {
            drop(state);
            return self.save_before(modal.tool);
        }
        drop(state);
        self.submit_modal(modal)
    }
    fn submit_modal(&self, modal: Modal) -> w::AnyResult<()> {
        if let Some(tool) = modal.tool {
            let mut state = self.state.borrow_mut();
            let value = modal.value();
            if let Some(id) = &modal.store_id {
                let editor = state.drawing().ok_or("missing editor")?;
                editor.edit_store(id, value);
                if !editor.visible(Tool::ManageStores) {
                    state.focus = Action::Draw(Tool::Canvas);
                }
                drop(state);
                self.redraw()?;
            } else if let (Some(text), Some(input), Some(editor)) =
                (modal.result.as_deref(), value, state.drawing())
            {
                editor.maintain(crate::book_tool::BookTool::Record, input, Some(text));
                state.focus = editor.book_focus();
                drop(state);
                self.redraw()?;
            } else {
                drop(state);
                self.finish_tool(tool, value)?;
            }
            let mut state = self.state.borrow_mut();
            if modal.input.is_some()
                && let Some(editor) = state.drawing()
                && !editor.notice.is_empty()
            {
                let message = core::mem::take(&mut editor.notice).into();
                state.modal = Some(Modal { message, ..modal });
                state.focus = Action::Field;
                return self.redraw();
            }
            return Ok(());
        }
        self.window.hwnd().DestroyWindow()?;
        Ok(())
    }
    pub(super) fn modal_key(&self, key: VK) -> w::AnyResult<()> {
        let mut state = self.state.borrow_mut();
        self.changed.set(true);
        if state
            .modal
            .as_mut()
            .and_then(Modal::choice_cursor)
            .is_some_and(|p| p.key(key))
        {
            state.focus = Action::Accept;
            drop(state);
            return self.redraw();
        }
        if state.object_key(key) || state.parameter_key(key) {
            drop(state);
            return self.redraw();
        }
        if let Some(choice) = state.modal.as_ref().and_then(|m| m.choice_key(key)) {
            drop(state);
            return self.modal_action(choice);
        }
        if let Action::Draw(Tool::Choose(lang)) = state.focus
            && let Some((_, step)) = [(VK::LEFT, -1), (VK::RIGHT, 1), (VK::UP, -3), (VK::DOWN, 3)]
                .into_iter()
                .find(|(k, _)| *k == key)
        {
            state.focus = Action::Draw(Tool::Choose(lang.next(step)));
            drop(state);
            return self.redraw();
        }
        if key == VK::ESCAPE {
            drop(state);
            return self.modal_action(Action::Dismiss);
        }
        if key == VK::RETURN
            && state.focus == Action::Field
            && !w::GetKeyState(VK::CONTROL).0
            && state.modal.as_mut().is_some_and(Modal::insert_break)
        {
            return self.redraw();
        }
        if key == VK::RETURN || (key == VK::SPACE && state.focus != Action::Field) {
            let action = if state.focus == Action::Field {
                Action::Accept
            } else {
                state.focus
            };
            drop(state);
            return self.modal_action(action);
        }
        if key == VK::TAB {
            state.tab();
        } else if state.focus == Action::Field
            && let Some(input) = state.modal.as_mut().and_then(|m| m.input.as_mut())
        {
            input.key(key, self.window.hwnd());
        }
        self.redraw()
    }
    pub(super) fn point_field(&self, point: (i32, i32)) -> w::AnyResult<bool> {
        let mut state = self.state.borrow_mut();
        if state.hit(point.0, point.1) != Some(Action::Field) {
            return Ok(false);
        }
        let [x, y, w, _] = state.field_bounds();
        state.focus = Action::Field;
        if let Some(input) = state.modal.as_mut().and_then(|m| m.input.as_mut())
            && let Some(surface) = self.surface.borrow().as_ref()
        {
            let pos = surface.field_hit(input, (point.0 - x - 8, point.1 - y - 5, w - 16))?;
            input.position(pos, w::GetKeyState(VK::SHIFT).0);
        }
        self.changed.set(true);
        Ok(true)
    }
}
