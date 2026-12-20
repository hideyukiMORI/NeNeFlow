use std::path::Path;

pub(crate) fn supported(path: &str) -> bool {
    let bytes = path.as_bytes();
    if bytes.len() < 4
        || bytes.len() > 4096
        || !bytes[0].is_ascii_alphabetic()
        || &bytes[1..3] != b":\\"
    {
        return false;
    }
    if path[3..].contains([':', '/', '"', '*', '?', '<', '>', '|'])
        || path.chars().any(char::is_control)
    {
        return false;
    }
    if path[3..]
        .split('\\')
        .any(|s| s.is_empty() || s.ends_with(['.', ' ']))
    {
        return false;
    }
    let Some((_, ext)) = path.rsplit_once('.') else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "pdf" | "docx" | "xlsx" | "pptx" | "txt" | "md" | "png" | "jpg" | "jpeg"
    )
}
pub fn manual_available(path: &str) -> bool {
    supported(path)
        && Path::new(path)
            .symlink_metadata()
            .is_ok_and(|m| m.is_file())
}

#[test]
fn guide_only_accepts_absolute_document_paths() {
    assert!(supported(r"C:\規程\承認.PDF"));
    for p in [
        r"relative.txt",
        r"\\host\file.pdf",
        r"C:\..\task.docx",
        r"C:\a.bat",
        r"C:\a.txt:alt.pdf",
        r"file:///C:/a.txt",
        r"C:\a.pdf.exe",
    ] {
        assert!(!supported(p));
    }
}
