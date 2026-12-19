use crate::ReadFailure;

#[derive(Debug, PartialEq, Eq)]
pub enum OpenFailure {
    Old(ReadFailure),
    New(ReadFailure),
}
