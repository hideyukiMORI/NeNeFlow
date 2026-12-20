use alloc::string::String;
use winsafe::{self as w, co, gui, prelude::*};

pub(super) fn select(window: &gui::WindowMain) -> w::AnyResult<Option<String>> {
    open(window, "BPMN / XML", "*.bpmn;*.xml")
}
pub(super) fn manual(window: &gui::WindowMain) -> w::AnyResult<Option<String>> {
    open(
        window,
        "手順書・資料",
        "*.pdf;*.docx;*.xlsx;*.pptx;*.txt;*.md;*.png;*.jpg;*.jpeg",
    )
}
pub(super) fn book(window: &gui::WindowMain, create: bool) -> w::AnyResult<Option<String>> {
    if create {
        save_as(window, "業務台帳を作成", "業務台帳", "flowbook")
    } else {
        open(window, "業務台帳", "*.flowbook")
    }
}
pub(super) fn backup(window: &gui::WindowMain) -> w::AnyResult<Option<String>> {
    save_as(
        window,
        "台帳をバックアップ（新しい名前）",
        "台帳バックアップ",
        "flowbackup",
    )
}
pub(super) fn recover(window: &gui::WindowMain) -> w::AnyResult<Option<(String, String)>> {
    let Some(source) = open(window, "台帳バックアップ", "*.flowbackup")? else {
        return Ok(None);
    };
    let path = save_as(window, "台帳を復元（新しい名前）", "業務台帳", "flowbook")?;
    Ok(path.map(|destination| (source, destination)))
}
fn open(window: &gui::WindowMain, label: &str, filter: &str) -> w::AnyResult<Option<String>> {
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
    dialog.SetFileTypes(&[(label, filter), ("すべてのファイル", "*.*")])?;
    if !dialog.Show(window.hwnd())? {
        return Ok(None);
    }
    Ok(Some(
        dialog.GetResult()?.GetDisplayName(co::SIGDN::FILESYSPATH)?,
    ))
}

pub(super) fn destination(window: &gui::WindowMain) -> w::AnyResult<Option<String>> {
    save_as(window, "新しい名前で保存", "BPMN", "bpmn")
}
pub(super) fn print_path(window: &gui::WindowMain) -> w::AnyResult<Option<String>> {
    save_as(
        window,
        "印刷プレビューを保存して開く（業務図のコピー）",
        "印刷プレビュー",
        "html",
    )
}
fn save_as(
    window: &gui::WindowMain,
    title: &str,
    label: &str,
    extension: &str,
) -> w::AnyResult<Option<String>> {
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
    dialog.SetTitle(title)?;
    dialog.SetOkButtonLabel("新規保存")?;
    dialog.SetDefaultExtension(extension)?;
    dialog.SetFileTypes(&[(label, &alloc::format!("*.{extension}"))])?;
    if !dialog.Show(window.hwnd())? {
        return Ok(None);
    }
    Ok(Some(
        dialog.GetResult()?.GetDisplayName(co::SIGDN::FILESYSPATH)?,
    ))
}
