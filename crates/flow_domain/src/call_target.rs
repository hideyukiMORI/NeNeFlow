#[derive(Debug)]
pub enum CallTarget<'a> {
    Create(crate::CallKind, &'a str),
    Existing(&'a crate::ElementId),
}
