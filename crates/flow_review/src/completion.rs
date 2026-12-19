#[derive(Debug, PartialEq, Eq)]
#[must_use]
pub enum Completion {
    Applied,
    Discarded,
}
