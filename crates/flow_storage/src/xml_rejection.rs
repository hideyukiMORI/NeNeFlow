#[derive(Debug, PartialEq, Eq)]
pub enum XmlRejection {
    Syntax,
    Doctype,
    WrongRoot,
    Depth,
    Elements,
    Value,
    Namespaces,
    DuplicateAttribute,
    ProcessCount,
    OutsideProcess,
    InvalidId,
    DuplicateId,
    MissingSource,
    MissingTarget,
    InvalidSource,
    InvalidTarget,
}
