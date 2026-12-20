#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentAccess {
    Native,
    Import,
    ReadOnly(crate::ImportLimit),
}
