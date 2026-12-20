use crate::{OpenFailure, ReadFailure};
use flow_review::ReviewRequest;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::vec::Vec;

pub(crate) const MAX_BYTES: usize = 32 * 1024 * 1024;

/// 両側を読み終えた入力。XML の妥当性はまだ保証しない。
#[derive(Debug, PartialEq, Eq)]
pub struct InputPair {
    old: Vec<u8>,
    new: Vec<u8>,
}

impl InputPair {
    pub fn open(request: &ReviewRequest, old: &Path, new: &Path) -> Result<Self, OpenFailure> {
        Ok(Self {
            old: read_file(request, old).map_err(OpenFailure::Old)?,
            new: read_file(request, new).map_err(OpenFailure::New)?,
        })
    }

    pub fn old_bytes(&self) -> &[u8] {
        &self.old
    }

    pub fn new_bytes(&self) -> &[u8] {
        &self.new
    }
}

fn read_file(request: &ReviewRequest, path: &Path) -> Result<Vec<u8>, ReadFailure> {
    if request.is_cancelled() {
        return Err(ReadFailure::Cancelled);
    }
    let file = File::open(path).map_err(|_| ReadFailure::Io)?;
    read_handle(file, MAX_BYTES, || request.is_cancelled())
}

pub(crate) fn read_handle(
    file: File,
    limit: usize,
    cancelled: impl FnMut() -> bool,
) -> Result<Vec<u8>, ReadFailure> {
    if !file.metadata().map_err(|_| ReadFailure::Io)?.is_file() {
        return Err(ReadFailure::NotFile);
    }
    read_bounded(file, limit, cancelled)
}

fn read_bounded(
    mut reader: impl Read,
    limit: usize,
    mut cancelled: impl FnMut() -> bool,
) -> Result<Vec<u8>, ReadFailure> {
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 64 * 1024];
    loop {
        if cancelled() {
            return Err(ReadFailure::Cancelled);
        }
        let length = chunk.len().min(limit - bytes.len() + 1);
        let n = reader
            .read(&mut chunk[..length])
            .map_err(|_| ReadFailure::Io)?;
        if n == 0 {
            break;
        }
        if n > limit - bytes.len() {
            return Err(ReadFailure::TooLarge);
        }
        bytes.extend_from_slice(&chunk[..n]);
    }
    if cancelled() {
        return Err(ReadFailure::Cancelled);
    }
    if bytes.is_empty() {
        return Err(ReadFailure::Empty);
    }

    Ok(bytes)
}

#[cfg(test)]
mod tests;
