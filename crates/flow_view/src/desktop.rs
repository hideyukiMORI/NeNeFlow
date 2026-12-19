use crate::{Intent, action::Action, controls::Controls, select::select, surface::Surface};
use alloc::{boxed::Box, rc::Rc};
use core::cell::RefCell;
use winsafe::{self as w, gui, prelude::*};

pub(super) struct Desktop {
    window: gui::WindowMain,
    drag: RefCell<Option<(i32, w::guard::ReleaseCaptureGuard)>>,
    state: RefCell<Controls>,
    surface: RefCell<Option<Surface>>,
    dispatch: Box<dyn Fn(Intent) -> Option<crate::Presentation>>,
}

impl Desktop {
    pub(super) fn new(
        window: gui::WindowMain,
        dispatch: impl Fn(Intent) -> Option<crate::Presentation> + 'static,
    ) -> Self {
        Self {
            window,
            drag: RefCell::new(None),
            state: RefCell::new(Controls::initial()),
            surface: RefCell::new(None),
            dispatch: Box::new(dispatch),
        }
    }

    pub(super) fn bind(self: &Rc<Self>) {
        let events = self.window.on();
        let ui = self.clone();
        events.wm_create(move |_| {
            ui.window.hwnd().SetTimer(1, 100, None)?;
            Ok(0)
        });
        let ui = self.clone();
        events.wm_destroy(move || {
            ui.surface.take();
            Ok(())
        });
        events.wm_erase_bkgnd(|_| Ok(1));
        let ui = self.clone();
        events.wm_paint(move || ui.paint());
        let ui = self.clone();
        events.wm_size(move |_| ui.redraw());
        let ui = self.clone();
        events.wm_timer(1, move || {
            let mode = ui.state.borrow().visibility();
            if let Some(text) = (ui.dispatch)(Intent::Poll(mode)) {
                ui.state.borrow_mut().present(text);
                ui.redraw()?;
            }
            Ok(())
        });
        self.bind_input();
        self.bind_scroll();
    }

    fn bind_scroll(self: &Rc<Self>) {
        let ui = self.clone();
        self.window.on().wm_l_button_down(move |e| {
            let scale = gui::dpi_x(100);
            let y = e.coords.y * 100 / scale;
            let bar = crate::scroll_bar::ScrollBar::for_state(&ui.state.borrow());
            if let Some(offset) = bar.grab(e.coords.x * 100 / scale, y) {
                let guard = ui.window.hwnd().SetCapture();
                ui.drag.replace(Some((offset, guard)));
                ui.state.borrow_mut().top = bar.position(y, offset);
                ui.redraw()?;
            }
            Ok(())
        });
        let ui = self.clone();
        self.window.on().wm_capture_changed(move |_| {
            drop(ui.drag.take());
            Ok(())
        });
    }

    fn bind_input(self: &Rc<Self>) {
        let events = self.window.on();
        let ui = self.clone();
        events.wm_mouse_wheel(move |e| {
            ui.state
                .borrow_mut()
                .scroll(-3 * isize::from(e.wheel_distance.signum()));
            ui.redraw()
        });
        let ui = self.clone();
        events.wm_key_down(move |e| {
            let action = ui.state.borrow_mut().key(e.vkey_code);
            ui.act(action)
        });
        let ui = self.clone();
        events.wm_mouse_move(move |e| {
            let mut state = ui.state.borrow_mut();
            let scale = gui::dpi_x(100);
            if let Some((offset, _guard)) = ui.drag.borrow().as_ref() {
                let bar = crate::scroll_bar::ScrollBar::for_state(&state);
                state.top = bar.position(e.coords.y * 100 / scale, *offset);
                drop(state);
                return ui.redraw();
            }
            let hover = Action::hit(
                state.width,
                state.height,
                e.coords.x * 100 / scale,
                e.coords.y * 100 / scale,
            );
            if hover != state.hover {
                state.hover = hover;
                drop(state);
                ui.redraw()?;
            }
            Ok(())
        });
        let ui = self.clone();
        events.wm_l_button_up(move |e| {
            if let Some((offset, guard)) = ui.drag.take() {
                drop(guard);
                let mut state = ui.state.borrow_mut();
                let bar = crate::scroll_bar::ScrollBar::for_state(&state);
                state.top = bar.position(e.coords.y * 100 / gui::dpi_x(100), offset);
                drop(state);
                return ui.redraw();
            }
            let state = ui.state.borrow();
            let scale = gui::dpi_x(100);
            let action = Action::hit(
                state.width,
                state.height,
                e.coords.x * 100 / scale,
                e.coords.y * 100 / scale,
            );
            drop(state);
            ui.act(action)
        });
    }

    fn act(&self, action: Option<Action>) -> w::AnyResult<()> {
        if let Some(action) = action {
            let path = if matches!(action, Action::Old | Action::New) {
                select(&self.window)?
            } else {
                None
            };
            let intent = self.state.borrow_mut().activate(action, path);
            if let Some(message) = intent.and_then(&self.dispatch) {
                self.state.borrow_mut().present(message);
            }
        }
        self.redraw()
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
