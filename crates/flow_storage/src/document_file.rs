use crate::{
    DocumentAccess, FileFailure as Failure, input_pair::read_handle, read_bpmn, write_bpmn,
};
use alloc::{format, vec::Vec};
use flow_domain::Process;
use std::fs::File;
use std::fs::{hard_link, remove_file, rename, symlink_metadata};
use std::io::{ErrorKind, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use std::path::PathBuf;

pub struct DocumentFile {
    access: DocumentAccess,
    path: PathBuf,
    bytes: Vec<u8>,
    process: Process,
}

impl DocumentFile {
    pub fn access(&self) -> DocumentAccess {
        self.access
    }
    pub fn process(&self) -> &Process {
        &self.process
    }
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn open(path: &Path) -> Result<Self, Failure> {
        let (_guard, bytes) = snapshot(path)?;
        let (process, access) = crate::bpmn::inspect(&bytes).map_err(Failure::Format)?;
        Ok(Self {
            access,
            path: path.into(),
            bytes,
            process,
        })
    }

    /// 別名保存は未使用の名前だけを受け付ける。
    pub fn create(path: &Path, process: &Process) -> Result<Self, Failure> {
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("bpmn"))
        {
            return Err(Failure::Extension);
        }
        Self::save(path, process, None)
    }

    pub fn replace(&self, process: &Process) -> Result<Self, Failure> {
        if self.access != DocumentAccess::Native {
            return Err(Failure::OriginalProtected);
        }
        Self::save(&self.path, process, Some(&self.bytes))
    }

    fn save(path: &Path, process: &Process, prior: Option<&[u8]>) -> Result<Self, Failure> {
        let bytes = write_bpmn(process).map_err(Failure::Format)?;
        store(path, &bytes, prior, Some(process))?;
        Ok(Self {
            access: DocumentAccess::Native,
            path: path.into(),
            bytes,
            process: process.clone(),
        })
    }
}

pub fn create_preview(path: &Path, html: &str) -> Result<(), Failure> {
    if !path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("html"))
        || path
            .file_name()
            .and_then(|f| f.to_str())
            .is_none_or(|n| n.contains(':'))
    {
        return Err(Failure::Extension);
    }
    store(path, html.as_bytes(), None, None)
}

pub(crate) fn store(
    path: &Path,
    bytes: &[u8],
    prior: Option<&[u8]>,
    process: Option<&Process>,
) -> Result<(), Failure> {
    if bytes.len() > crate::input_pair::MAX_BYTES {
        return Err(Failure::Verify);
    }
    store_checked(path, bytes, prior, process)
}

pub(crate) fn store_backup(path: &Path, bytes: &[u8]) -> Result<(), Failure> {
    if bytes.len() > crate::ledger::MAX_BACKUP {
        return Err(Failure::Verify);
    }
    store_checked(path, bytes, None, None)
}

fn store_checked(
    path: &Path,
    bytes: &[u8],
    prior: Option<&[u8]>,
    process: Option<&Process>,
) -> Result<(), Failure> {
    let (temp, file) = reserve(path)?;
    let outcome = stage(file, &temp, bytes, process).and_then(|guard| {
        let result = publish(&temp, path, prior);
        drop(guard);
        result
    });
    if outcome.is_err() || prior.is_none() {
        let _cleanup = remove_file(&temp);
    }
    outcome
}
pub(crate) fn snapshot(path: &Path) -> Result<(File, Vec<u8>), Failure> {
    snapshot_limited(path, crate::input_pair::MAX_BYTES)
}
pub(crate) fn snapshot_limited(path: &Path, limit: usize) -> Result<(File, Vec<u8>), Failure> {
    if !symlink_metadata(path).is_ok_and(|m| m.is_file()) {
        return Err(Failure::Read);
    }
    // 読取と改名を共有し、照合から置換まで他の書込を止める。
    let guard = File::options()
        .read(true)
        .share_mode(1 | 4)
        .open(path)
        .map_err(|_| Failure::Read)?;
    let bytes = read_handle(guard.try_clone().map_err(|_| Failure::Read)?, limit, || {
        false
    })
    .map_err(|_| Failure::Read)?;
    Ok((guard, bytes))
}

fn reserve(path: &Path) -> Result<(PathBuf, File), Failure> {
    let folder = path.parent().ok_or(Failure::Write)?;
    for n in 0..64 {
        let temp = folder.join(format!(".neneflow-{n}.tmp"));
        if temp == path {
            continue;
        }
        match File::options()
            .write(true)
            .create_new(true)
            .share_mode(0)
            .open(&temp)
        {
            Ok(file) => return Ok((temp, file)),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            Err(_) => return Err(Failure::Write),
        }
    }
    Err(Failure::Write)
}

fn stage(
    mut file: File,
    temp: &Path,
    bytes: &[u8],
    process: Option<&Process>,
) -> Result<File, Failure> {
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|_| Failure::Write)?;
    drop(file);
    let (guard, stored) = snapshot_limited(temp, bytes.len()).map_err(|_| Failure::Verify)?;
    if stored != bytes {
        return Err(Failure::Verify);
    }
    if let Some(p) = process
        && &read_bpmn(&stored).map_err(Failure::Format)? != p
    {
        return Err(Failure::Verify);
    }
    Ok(guard)
}

fn publish(temp: &Path, path: &Path, prior: Option<&[u8]>) -> Result<(), Failure> {
    if let Some(expected) = prior {
        let (_guard, current) = snapshot(path).map_err(|_| Failure::Conflict)?;
        if current != expected {
            return Err(Failure::Conflict);
        }
        return rename(temp, path).map_err(|_| Failure::Write);
    }
    hard_link(temp, path).map_err(|error| {
        if error.kind() == ErrorKind::AlreadyExists {
            Failure::Conflict
        } else {
            Failure::Write
        }
    })
}

#[cfg(test)]
mod tests;
