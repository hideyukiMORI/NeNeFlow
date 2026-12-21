use crate::{Language, canvas_text::CanvasText};
use alloc::string::String;
use winsafe::{self as w, co, gui, prelude::*};

pub(super) fn select(window: &gui::WindowMain, t: &CanvasText) -> w::AnyResult<Option<String>> {
    open(window, "BPMN / XML", "*.bpmn;*.xml", t)
}
pub(super) fn manual(window: &gui::WindowMain) -> w::AnyResult<Option<String>> {
    open(
        window,
        "手順書・資料",
        "*.pdf;*.docx;*.xlsx;*.pptx;*.txt;*.md;*.png;*.jpg;*.jpeg",
        Language::Ja.text(),
    )
}
pub(super) fn book(window: &gui::WindowMain, create: bool) -> w::AnyResult<Option<String>> {
    if create {
        save_as(
            window,
            "業務台帳を作成",
            FileType::Ledger,
            Language::Ja.text(),
        )
    } else {
        open(window, "業務台帳", "*.flowbook", Language::Ja.text())
    }
}
pub(super) fn backup(window: &gui::WindowMain) -> w::AnyResult<Option<String>> {
    save_as(
        window,
        "台帳をバックアップ（新しい名前）",
        FileType::Backup,
        Language::Ja.text(),
    )
}
pub(super) fn recover(window: &gui::WindowMain) -> w::AnyResult<Option<(String, String)>> {
    let Some(source) = open(
        window,
        "台帳バックアップ",
        "*.flowbackup",
        Language::Ja.text(),
    )?
    else {
        return Ok(None);
    };
    let path = save_as(
        window,
        "台帳を復元（新しい名前）",
        FileType::Ledger,
        Language::Ja.text(),
    )?;
    Ok(path.map(|destination| (source, destination)))
}
fn open(
    window: &gui::WindowMain,
    label: &str,
    filter: &str,
    t: &CanvasText,
) -> w::AnyResult<Option<String>> {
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
    dialog.SetFileTypes(&[(label, filter), (t.all_files, "*.*")])?;
    if !dialog.Show(window.hwnd())? {
        return Ok(None);
    }
    Ok(Some(
        dialog.GetResult()?.GetDisplayName(co::SIGDN::FILESYSPATH)?,
    ))
}

pub(super) fn destination(
    window: &gui::WindowMain,
    t: &CanvasText,
) -> w::AnyResult<Option<String>> {
    save_as(window, t.save_new_title, FileType::Diagram, t)
}
pub(super) fn print_path(window: &gui::WindowMain, t: &CanvasText) -> w::AnyResult<Option<String>> {
    save_as(window, t.printing.destination, FileType::Preview, t)
}

enum FileType {
    Diagram,
    Preview,
    Ledger,
    Backup,
}

fn save_as(
    window: &gui::WindowMain,
    title: &str,
    kind: FileType,
    t: &CanvasText,
) -> w::AnyResult<Option<String>> {
    let (label, extension) = match kind {
        FileType::Diagram => ("BPMN", "bpmn"),
        FileType::Preview => (t.printing.preview, "html"),
        FileType::Ledger => ("業務台帳", "flowbook"),
        FileType::Backup => ("台帳バックアップ", "flowbackup"),
    };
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
    dialog.SetOkButtonLabel(t.save_new)?;
    dialog.SetDefaultExtension(extension)?;
    dialog.SetFileTypes(&[(label, &alloc::format!("*.{extension}"))])?;
    if !dialog.Show(window.hwnd())? {
        return Ok(None);
    }
    Ok(Some(
        dialog.GetResult()?.GetDisplayName(co::SIGDN::FILESYSPATH)?,
    ))
}
