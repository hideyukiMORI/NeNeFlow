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

pub(super) fn destination(window: &gui::WindowMain) -> w::AnyResult<Option<String>> {
    let dialog = w::CoCreateInstance::<w::IFileSaveDialog>(
        &co::CLSID::FileSaveDialog,
        None::<&w::IUnknown>,
        co::CLSCTX::INPROC_SERVER,
    )?;
    dialog.SetOptions(
        dialog.GetOptions()?
            | co::FOS::FORCEFILESYSTEM
            | co::FOS::PATHMUSTEXIST
            | co::FOS::DONTADDTORECENT
            | co::FOS::NOTESTFILECREATE,
    )?;
    dialog.SetTitle("新しい名前で保存")?;
    dialog.SetOkButtonLabel("新規保存")?;
    dialog.SetDefaultExtension("bpmn")?;
    dialog.SetFileTypes(&[("BPMN", "*.bpmn")])?;
    if !dialog.Show(window.hwnd())? {
        return Ok(None);
    }
    Ok(Some(
        dialog.GetResult()?.GetDisplayName(co::SIGDN::FILESYSPATH)?,
    ))
}
