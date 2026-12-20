#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FileStatus {
    Idle,
    Opening,
    Saving,
}
