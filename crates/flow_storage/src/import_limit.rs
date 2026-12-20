#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportLimit {
    Attribute,
    Extension,
    Structure,
    Diagram,
    Annotation,
    Version,
    EditRules,
}
