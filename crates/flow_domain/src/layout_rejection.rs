#[derive(Debug, PartialEq, Eq)]
pub enum LayoutRejection {
    NonFinite,
    InvalidSize,
    TooFewPoints,
}
