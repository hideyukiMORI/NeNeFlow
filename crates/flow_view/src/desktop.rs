use crate::{Intent, action::Action, controls::Controls, select::select, surface::Surface};
use accesskit_windows::SubclassingAdapter;
use alloc::{boxed::Box, rc::Rc};
use core::cell::RefCell;
use std::sync::mpsc::{Receiver, sync_channel};
use winsafe::{self as w, gui, prelude::*};

mod drawing;
mod files;
mod prompt;
use crate::tool::Tool;
pub(super) struct Desktop {
    window: gui::WindowMain,
    after_save: core::cell::Cell<files::AfterSave>,
    drag: core::cell::Cell<Option<i32>>,
    capture: RefCell<Option<w::guard::ReleaseCaptureGuard>>,
    state: Rc<RefCell<Controls>>,
    adapter: RefCell<Option<SubclassingAdapter>>,
    changed: core::cell::Cell<bool>,
    receiver: RefCell<Option<Receiver<(Action, accesskit::ActionRequest)>>>,
    surface: RefCell<Option<Surface>>,
    dispatch: Box<dyn Fn(Intent) -> Option<crate::Presentation>>,
}

impl Desktop {
    pub(super) fn new(
        window: gui::WindowMain,
        dispatch: impl Fn(Intent) -> Option<crate::Presentation> + 'static,
        editor: crate::editor::Editor,
    ) -> Self {
        let mut controls = Controls::initial();
        controls.editor = Some(editor);
        controls.focus = Action::Draw(Tool::Canvas);
        for intent in [Intent::LoadLanguage, Intent::LoadTheme, Intent::LoadGrid] {
            if let Some(message) = dispatch(intent) {
                controls.present(message);
            }
        }
        Self {
            window,
            after_save: core::cell::Cell::new(files::AfterSave::Stay),
            drag: core::cell::Cell::new(None),
            capture: RefCell::new(None),
            state: Rc::new(RefCell::new(controls)),
            adapter: RefCell::new(None),
            changed: core::cell::Cell::new(true),
            receiver: RefCell::new(None),
            surface: RefCell::new(None),
            dispatch: Box::new(dispatch),
        }
    }

    pub(super) fn bind(self: &Rc<Self>) {
        let events = self.window.on();
        let ui = self.clone();
        events.wm_create(move |_| {
            ui.update_title()?;
            ui.install();
            ui.frame_colors();
            ui.window.hwnd().DragAcceptFiles(true);
            ui.window.hwnd().SetTimer(1, 100, None)?;
            Ok(0)
        });
        let ui = self.clone();
        events.wm_destroy(move || {
            ui.adapter.take();
            ui.surface.take();
            Ok(())
        });
        events.wm_erase_bkgnd(|_| Ok(1));
        let ui = self.clone();
        events.wm_paint(move || ui.paint());
        let ui = self.clone();
        events.wm_size(move |_| {
            ui.changed.set(true);
            ui.redraw()
        });
        let ui = self.clone();
        events.wm_timer(1, move || {
            if ui.window.hwnd().IsWindowEnabled() {
                ui.command()?;
                ui.poll_file()?;
            }
            let mode = ui.state.borrow().visibility();
            if let Some(text) = (ui.dispatch)(Intent::Poll(mode)) {
                ui.state.borrow_mut().present(text);
                ui.changed.set(true);
                ui.redraw()?;
            }
            Ok(())
        });
        self.bind_modal();
        self.bind_editor();
        self.bind_input();
        self.bind_scroll();
        self.bind_drop();
    }
    fn bind_drop(self: &Rc<Self>) {
        let events = self.window.on();
        let ui = self.clone();
        events.wm_drop_files(move |e| {
            let paths = e
                .hdrop
                .DragQueryFile()?
                .take(3)
                .collect::<w::SysResult<alloc::vec::Vec<_>>>()?;
            let (point, client) = e.hdrop.DragQueryPoint();
            let scale = gui::dpi_x(100);
            let mut state = ui.state.borrow_mut();
            let side = client
                .then(|| {
                    Action::hit(
                        state.width,
                        state.height,
                        point.x * 100 / scale,
                        point.y * 100 / scale,
                    )
                })
                .flatten();
            let intent = state.dropped(paths, side);
            drop(state);
            if let Some(command) = intent {
                (ui.dispatch)(command);
            }
            ui.changed.set(true);
            ui.redraw()
        });
    }

    fn install(&self) {
        let (send, receive) = sync_channel(32);
        self.receiver.replace(Some(receive));
        let hwnd = accesskit_windows::HWND(self.window.hwnd().ptr());
        self.adapter.replace(Some(SubclassingAdapter::new(
            hwnd,
            crate::accessible::Accessible(self.state.clone()),
            crate::commands::Commands(send),
        )));
    }

    fn command(&self) -> w::AnyResult<()> {
        let item = self
            .receiver
            .borrow()
            .as_ref()
            .and_then(|rx| rx.try_recv().ok());
        if let Some((action, kind)) = item
            && self.state.borrow().enabled(action)
        {
            if kind.action == accesskit::Action::SetValue {
                if action == Action::Search
                    && let Some(accesskit::ActionData::Value(value)) = &kind.data
                {
                    self.state.borrow_mut().search(value);
                    self.changed.set(true);
                    return self.redraw();
                }
                if action == Action::Field
                    && let Some(accesskit::ActionData::Value(value)) = kind.data
                    && let Some(input) = self
                        .state
                        .borrow_mut()
                        .modal
                        .as_mut()
                        .and_then(|m| m.input.as_mut())
                {
                    input.set(&value);
                    self.changed.set(true);
                    self.redraw()?;
                }
            } else if kind.action == accesskit::Action::Focus {
                self.state.borrow_mut().focus = action;
                self.changed.set(true);
                self.redraw()?;
            } else {
                self.act(Some(action))?;
            }
        }
        Ok(())
    }

    fn publish(&self) {
        let events = self.adapter.borrow_mut().as_mut().and_then(|adapter| {
            adapter.update_if_active(|| crate::accessible::tree(&self.state.borrow()))
        });
        if let Some(events) = events {
            events.raise();
        }
    }

    fn bind_scroll(self: &Rc<Self>) {
        let ui = self.clone();
        self.window.on().wm_l_button_down(move |e| {
            let scale = gui::dpi_x(100);
            let y = e.coords.y * 100 / scale;
            let bar = crate::scroll_bar::ScrollBar::for_state(&ui.state.borrow());
            if ui.point_field((e.coords.x * 100 / scale, y))? {
                return ui.redraw();
            }
            if ui.canvas_down((e.coords.x * 100 / scale, y)) {
                ui.capture.replace(Some(ui.window.hwnd().SetCapture()));
                return ui.redraw();
            }
            let in_picker = ui.state.borrow().preview.is_some()
                || ui.state.borrow().editing()
                || ui.state.borrow().modal.is_some();
            if !in_picker && let Some(offset) = bar.grab(e.coords.x * 100 / scale, y) {
                ui.drag.set(Some(offset));
                ui.state.borrow_mut().top = bar.position(y, offset);
            } else if !ui.state.borrow_mut().press(e.coords.x * 100 / scale, y) {
                return Ok(());
            }
            ui.capture.replace(Some(ui.window.hwnd().SetCapture()));
            ui.redraw()
        });
        let ui = self.clone();
        self.window.on().wm_capture_changed(move |_| {
            ui.drag.set(None);
            ui.state.borrow_mut().pressed = None;
            if let Some(editor) = ui.state.borrow_mut().drawing() {
                editor.drag = None;
            }
            drop(ui.capture.take());
            ui.redraw()
        });
    }

    fn bind_input(self: &Rc<Self>) {
        let events = self.window.on();
        let ui = self.clone();
        events.wm_mouse_wheel(move |e| {
            if ui.state.borrow().preview.is_some() {
                let action = if e.wheel_distance > 0 {
                    Action::PageBack
                } else {
                    Action::PageNext
                };
                return ui.act(Some(action));
            }
            if ui.state.borrow().modal.is_some() {
                return Ok(());
            }
            let mut state = ui.state.borrow_mut();
            if let Some(editor) = state.drawing() {
                if editor.guides.open {
                    editor.guides.shift(-isize::from(e.wheel_distance.signum()));
                    state.focus = editor.guide_focus();
                } else if editor.library.open {
                    editor
                        .library
                        .shift(-isize::from(e.wheel_distance.signum()));
                    let focus = editor.book_focus();
                    state.focus = focus;
                } else {
                    editor
                        .view
                        .zoom_at(10 * i32::from(e.wheel_distance.signum()), editor.cursor);
                    editor.motion(editor.cursor);
                }
                drop(state);
                ui.changed.set(true);
                return ui.redraw();
            }
            drop(state);
            ui.state
                .borrow_mut()
                .scroll(-3 * isize::from(e.wheel_distance.signum()));
            ui.redraw()
        });
        self.bind_keys();
        self.bind_motion();
    }
    fn bind_keys(self: &Rc<Self>) {
        let events = self.window.on();
        let ui = self.clone();
        events.wm_key_down(move |e| {
            if ui.state.borrow().modal.is_some() {
                return ui.modal_key(e.vkey_code);
            }
            if e.vkey_code == w::co::VK::SHIFT {
                return ui.shift_drag(true);
            }
            if e.vkey_code == w::co::VK::CHAR_G && e.key_was_previously_down {
                return Ok(());
            }
            // 名称入力中は配置位置を固定し、作図に戻った最初のキーで修飾状態を取り直す。
            if let Some(editor) = ui.state.borrow_mut().drawing() {
                editor.free_move = w::GetKeyState(w::co::VK::SHIFT).0;
            }
            let action = ui.state.borrow_mut().key(e.vkey_code);
            if ui.state.borrow().preview.is_some() && action.is_none() {
                ui.frame_colors();
            }
            ui.changed.set(true);
            ui.act(action)
        });
        let ui = self.clone();
        events.wm_key_up(move |e| {
            if e.vkey_code == w::co::VK::SHIFT {
                return ui.shift_drag(false);
            }
            Ok(())
        });
    }
    fn shift_drag(&self, free: bool) -> w::AnyResult<()> {
        let mut state = self.state.borrow_mut();
        if let Some(editor) = state.drawing()
            && editor.free_move != free
        {
            editor.free_move = free;
            if editor.drag.is_none() && !matches!(editor.tool, Tool::Place(_)) {
                return Ok(());
            }
            editor.motion(editor.cursor);
            drop(state);
            return self.redraw();
        }
        Ok(())
    }
    fn bind_motion(self: &Rc<Self>) {
        let events = self.window.on();
        let ui = self.clone();
        events.wm_mouse_move(move |e| {
            let mut state = ui.state.borrow_mut();
            let scale = gui::dpi_x(100);
            if let Some(offset) = ui.drag.get() {
                let bar = crate::scroll_bar::ScrollBar::for_state(&state);
                state.top = bar.position(e.coords.y * 100 / scale, offset);
                drop(state);
                return ui.redraw();
            }
            let hover = state.hit(e.coords.x * 100 / scale, e.coords.y * 100 / scale);
            let canvas = hover == Some(Action::Draw(Tool::Canvas));
            if canvas && let Some(editor) = state.drawing() {
                editor.free_move = e.vkey_code.has(w::co::MK::SHIFT);
                editor.motion((e.coords.x * 100 / scale, e.coords.y * 100 / scale));
            }
            if hover != state.hover || canvas {
                state.hover = hover;
                drop(state);
                ui.redraw()?;
            }
            Ok(())
        });
        let ui = self.clone();
        events.wm_l_button_up(move |e| {
            let Some(guard) = ui.capture.take() else {
                return Ok(());
            };
            if let Some(offset) = ui.drag.take() {
                drop(guard);
                let mut state = ui.state.borrow_mut();
                let bar = crate::scroll_bar::ScrollBar::for_state(&state);
                state.top = bar.position(e.coords.y * 100 / gui::dpi_x(100), offset);
                drop(state);
                return ui.redraw();
            }
            let scale = gui::dpi_x(100);
            let action = ui.canvas_up(
                (e.coords.x * 100 / scale, e.coords.y * 100 / scale),
                e.vkey_code,
            );
            drop(guard);
            ui.act(action)
        });
    }

    fn act(&self, action: Option<Action>) -> w::AnyResult<()> {
        if let Some(action) = action {
            if self.state.borrow().modal.is_some() {
                return self.modal_action(action);
            }
            if let Action::Draw(tool) = action {
                return self.draw_action(tool);
            }
            let path = if matches!(action, Action::Old | Action::New) {
                let t = self.state.borrow().text();
                select(&self.window, t)?
            } else {
                None
            };
            let intent = self.state.borrow_mut().activate(action, path);
            if matches!(
                action,
                Action::Base(_) | Action::Accent(_) | Action::Reset | Action::Back | Action::Apply
            ) {
                self.frame_colors();
            }
            self.changed.set(true);
            if let Some(message) = intent.and_then(&self.dispatch) {
                self.state.borrow_mut().present(message);
            }
        }
        self.redraw()
    }

    fn frame_colors(&self) {
        let theme = {
            let state = self.state.borrow();
            state.preview.unwrap_or(state.theme)
        };
        let color = |rgb: u32| {
            let [_, r, g, b] = rgb.to_be_bytes();
            w::COLORREF::from_rgb(r, g, b)
        };
        for attribute in [
            w::DwmAttr::CaptionColor(color(theme.band())),
            w::DwmAttr::TextColor(color(theme.ink())),
            w::DwmAttr::BorderColor(color(theme.focus())),
        ] {
            if self.window.hwnd().DwmSetWindowAttribute(attribute).is_err() {
                break;
            }
        }
    }

    fn update_title(&self) -> w::AnyResult<()> {
        let title = self.state.borrow().text().window;
        self.window.hwnd().SetWindowText(title)?;
        Ok(())
    }

    fn redraw(&self) -> w::AnyResult<()> {
        self.window.hwnd().InvalidateRect(None, false)?;
        Ok(())
    }

    fn paint(&self) -> w::AnyResult<()> {
        let hwnd = self.window.hwnd();
        let _paint = hwnd.BeginPaint()?;
        let rect = hwnd.GetClientRect()?;
        if rect.right <= 0 || rect.bottom <= 0 {
            return Ok(());
        }
        let scale = gui::dpi_x(100);
        let size = (rect.right as u32, rect.bottom as u32);
        let mut state = self.state.borrow_mut();
        state.width = rect.right * 100 / scale;
        state.height = rect.bottom * 100 / scale;
        state.scroll(0);
        drop(state);
        if self.changed.replace(false) {
            self.publish();
        }
        let state = self.state.borrow();
        let mut slot = self.surface.borrow_mut();
        if slot.is_none() {
            *slot = Some(Surface::new(hwnd, size, scale)?);
        }
        if let Some(surface) = slot.as_mut() {
            match surface.draw(size, &state) {
                Ok(()) => {}
                Err(mltg::Error::RecreateTarget) => {
                    slot.take();
                    self.redraw()?;
                }
                Err(error @ mltg::Error::Other(..)) => return Err(error.into()),
            }
        }
        Ok(())
    }
}
