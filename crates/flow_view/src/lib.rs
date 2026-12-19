#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;
mod controls;
mod intent;
mod layout_visibility;
pub use layout_visibility::LayoutVisibility;
mod select;
use alloc::{rc::Rc, string::String};
use controls::Controls;
pub use intent::Intent;
use winsafe::{self as w, co, gui, prelude::*};

pub fn run(dispatch: impl Fn(Intent) -> Option<String> + 'static) -> w::AnyResult<()> {
    let _apartment = w::CoInitializeEx(co::COINIT::APARTMENTTHREADED)?;
    let window = gui::WindowMain::new(gui::WindowMainOpts {
        title: "NeNe Flow   |   BPMN 変更レビュー",
        size: gui::dpi(840, 600),
        ..Default::default()
    });
    let controls = Controls::new(&window, Rc::new(dispatch));
    controls.bind(&window);
    window.on().wm_get_min_max_info(|event| {
        let (width, height) = gui::dpi(512, 400);
        let minimum = &mut event.info.ptMinTrackSize;
        minimum.x = minimum.x.max(width);
        minimum.y = minimum.y.max(height);
        Ok(())
    });
    let owner = window.clone();
    window.on().wm_create(move |_| {
        owner.hwnd().SetTimer(1, 100, None)?;
        Ok(0)
    });
    window.on().wm_timer(1, move || controls.refresh());
    window.run_main(None)?;
    Ok(())
}
