#[derive(Debug, PartialEq, Eq)]
pub enum ReadFailure {
    Cancelled,
    Empty,
    TooLarge,
    Io,
    NotFile,
}
