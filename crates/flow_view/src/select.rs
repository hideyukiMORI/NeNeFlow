use alloc::string::String;
use winsafe::{self as w, co, gui, prelude::*};

pub(super) fn select(window: &gui::WindowMain) -> w::AnyResult<Option<String>> {
    let dialog = w::CoCreateInstance::<w::IFileOpenDialog>(
        &co::CLSID::FileOpenDialog,
        None::<&w::IUnknown>,
        co::CLSCTX::INPROC_SERVER,
    )?;
    dialog.SetOptions(
        dialog.GetOptions()?
            | co::FOS::FORCEFILESYSTEM
            | co::FOS::FILEMUSTEXIST
            | co::FOS::DONTADDTORECENT,
    )?;
    dialog.SetFileTypes(&[("BPMN / XML", "*.bpmn;*.xml"), ("すべてのファイル", "*.*")])?;
    if !dialog.Show(window.hwnd())? {
        return Ok(None);
    }
    Ok(Some(
        dialog.GetResult()?.GetDisplayName(co::SIGDN::FILESYSPATH)?,
    ))
}
