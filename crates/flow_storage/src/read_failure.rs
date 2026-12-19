#[derive(Debug, PartialEq, Eq)]
pub enum ReadFailure {
    Empty,
    TooLarge,
    Io,
    NotFile,
}
