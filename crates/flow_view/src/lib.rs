#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;
extern crate std;
mod accessible;
mod action;
mod association_panel;
mod commands;
mod controls;
mod diagrams;
mod element_key;
mod glyph;
mod link_entry;
mod node_symbol;
mod presentation;
pub use diagrams::Diagrams;
pub use presentation::Presentation;
mod book_command;
mod book_tool;
mod guide_tool;
mod guides;
mod library;
pub use book_command::BookCommand;
pub use flow_domain::{GuideChange, GuideKey, MaintenanceChange};
mod drawing;
mod print;
mod projection;
mod route_kind;
pub use print::print_preview;
mod external_notice;
mod file_status;
pub use external_notice::ExternalNotice;
pub use file_status::FileStatus;
mod alignment;
mod canvas_text;
mod drag_preview;
mod editor;
mod gesture;
mod grid;
mod language;
pub use grid::Grid;
pub use language::Language;
mod input;
mod list_cursor;
mod modal;
mod object_panel;
mod object_step;
mod parameter_details;
mod parameter_panel;
mod parameter_prompt;
mod set_action;
mod set_panel;
mod sheet;
mod tool;
mod viewport;
pub use canvas_text::{DrawingMessage, XmlMessage};
pub use drawing::Drawing;
pub use flow_domain::{BusinessId, DiagramRejection, Edition};
pub use sheet::Sheet;
mod call_picker;
mod desktop;
mod event_picker;
mod intent;
mod item_picker;
mod labels;
mod mark;
mod message_picker;
mod painter;
mod scroll_bar;
mod select;
mod selection;
mod store_entry;
mod store_picker;
mod store_setting;
mod surface;
mod target_picker;
mod theme;
pub use theme::Theme;
mod picker;
use alloc::rc::Rc;
use desktop::Desktop;
pub use flow_review::LayoutVisibility;
pub use intent::Intent;
use winsafe::{self as w, co, gui, prelude::*};

pub fn run(
    sheet: Sheet,
    draw: impl Fn(crate::Language, Drawing<'_>) -> Result<Sheet, &'static str> + 'static,
    dispatch: impl Fn(Intent) -> Option<crate::Presentation> + 'static,
) -> w::AnyResult<()> {
    let _apartment = w::CoInitializeEx(co::COINIT::APARTMENTTHREADED)?;
    let window = gui::WindowMain::new(gui::WindowMainOpts {
        title: "NeNe Flow",
        size: gui::dpi(1180, 720),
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
    let ui = Rc::new(Desktop::new(
        window.clone(),
        dispatch,
        editor::Editor::new(sheet, alloc::boxed::Box::new(draw)),
    ));
    ui.bind();
    window.run_main(None)?;
    Ok(())
}
