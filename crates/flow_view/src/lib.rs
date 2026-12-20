#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;
extern crate std;
mod accessible;
mod action;
mod commands;
mod controls;
mod diagrams;
mod element_key;
mod glyph;
mod presentation;
pub use diagrams::Diagrams;
pub use presentation::Presentation;
mod desktop;
mod intent;
mod labels;
mod mark;
mod painter;
mod scroll_bar;
mod select;
mod selection;
mod surface;
mod theme;
use alloc::rc::Rc;
use desktop::Desktop;
pub use flow_review::LayoutVisibility;
pub use intent::Intent;
use winsafe::{self as w, co, gui, prelude::*};

pub fn run(dispatch: impl Fn(Intent) -> Option<crate::Presentation> + 'static) -> w::AnyResult<()> {
    let _apartment = w::CoInitializeEx(co::COINIT::APARTMENTTHREADED)?;
    let window = gui::WindowMain::new(gui::WindowMainOpts {
        title: "NeNe Flow   |   BPMN 変更レビュー",
        size: gui::dpi(1060, 680),
        style: co::WS::OVERLAPPEDWINDOW | co::WS::CLIPCHILDREN,
        process_dlg_msgs: false,
        ..Default::default()
    });
    window.on().wm_get_min_max_info(|event| {
        let (width, height) = gui::dpi(700, 590);
        let min = &mut event.info.ptMinTrackSize;
        min.x = min.x.max(width);
        min.y = min.y.max(height);
        Ok(())
    });
    let ui = Rc::new(Desktop::new(window.clone(), dispatch));
    ui.bind();
    window.run_main(None)?;
    Ok(())
}
