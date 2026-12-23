#[derive(Debug)]
pub enum MessageTarget<'a> {
    Create(&'a str),
    Existing(&'a crate::ElementId),
    Clear,
}
