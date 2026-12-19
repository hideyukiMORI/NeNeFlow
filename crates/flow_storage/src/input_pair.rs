use crate::{OpenFailure, ReadFailure};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::vec::Vec;

const MAX_BYTES: usize = 32 * 1024 * 1024;

/// 両側を読み終えた入力。XML の妥当性はまだ保証しない。
#[derive(Debug, PartialEq, Eq)]
pub struct InputPair {
    old: Vec<u8>,
    new: Vec<u8>,
}

impl InputPair {
    pub fn open(old: &Path, new: &Path) -> Result<Self, OpenFailure> {
        Ok(Self {
            old: read_file(old).map_err(OpenFailure::Old)?,
            new: read_file(new).map_err(OpenFailure::New)?,
        })
    }

    pub fn old_bytes(&self) -> &[u8] {
        &self.old
    }

    pub fn new_bytes(&self) -> &[u8] {
        &self.new
    }
}

fn read_file(path: &Path) -> Result<Vec<u8>, ReadFailure> {
    let file = File::open(path).map_err(|_| ReadFailure::Io)?;
    if !file.metadata().map_err(|_| ReadFailure::Io)?.is_file() {
        return Err(ReadFailure::NotFile);
    }
    read_bounded(file, MAX_BYTES)
}

fn read_bounded(reader: impl Read, limit: usize) -> Result<Vec<u8>, ReadFailure> {
    let mut bytes = Vec::new();
    reader
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| ReadFailure::Io)?;
    if bytes.is_empty() {
        return Err(ReadFailure::Empty);
    }
    if bytes.len() > limit {
        return Err(ReadFailure::TooLarge);
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests;
