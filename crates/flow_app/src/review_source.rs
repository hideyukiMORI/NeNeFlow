use flow_storage::ParsedPair;
use std::path::PathBuf;

pub(crate) enum ReviewSource {
    Files(PathBuf, PathBuf),
    Versions(alloc::boxed::Box<ParsedPair>),
}
