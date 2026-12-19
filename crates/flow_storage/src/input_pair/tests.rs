use super::{InputPair, OpenFailure, Path, Read, ReadFailure, read_bounded, read_file};
use std::io::{ErrorKind, Result};

#[test]
fn empty_limit_and_first_excess_byte() {
    assert_eq!(read_bounded(&b""[..], 3), Err(ReadFailure::Empty));
    assert_eq!(read_bounded(&b"abc"[..], 3).as_deref(), Ok(&b"abc"[..]));
    let mut input = &b"abcdef"[..];
    assert_eq!(read_bounded(&mut input, 3), Err(ReadFailure::TooLarge));
    assert_eq!(input, b"ef");
}

struct Broken;

impl Read for Broken {
    fn read(&mut self, _buf: &mut [u8]) -> Result<usize> {
        Err(ErrorKind::UnexpectedEof.into())
    }
}

#[test]
fn incomplete_bytes_are_discarded() {
    assert_eq!(read_bounded(b"x".chain(Broken), 3), Err(ReadFailure::Io));
}

#[test]
fn both_files_survive_success_and_failure() -> core::result::Result<(), ReadFailure> {
    let old = Path::new("Cargo.toml");
    let new = Path::new("src/lib.rs");
    let missing = Path::new("Cargo.toml/missing");
    let before = read_file(old)?;
    let after = read_file(new)?;
    let pair = InputPair::open(old, new);
    assert_eq!(
        pair.as_ref().map(InputPair::old_bytes),
        Ok(before.as_slice())
    );
    assert_eq!(
        pair.as_ref().map(InputPair::new_bytes),
        Ok(after.as_slice())
    );
    assert_eq!(
        InputPair::open(missing, new),
        Err(OpenFailure::Old(ReadFailure::Io))
    );
    assert_eq!(
        InputPair::open(old, missing),
        Err(OpenFailure::New(ReadFailure::Io))
    );
    assert_eq!(read_file(old)?, before);
    assert_eq!(read_file(new)?, after);
    Ok(())
}
