#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopMarker {
    Standard,
    Sequential,
    Parallel,
}
