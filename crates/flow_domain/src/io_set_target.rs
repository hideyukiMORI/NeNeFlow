/// Direction and zero-based declaration position also identify sets without an XML id.
#[derive(Debug, Clone, Copy)]
pub struct IoSetTarget<'a> {
    pub task: &'a crate::ElementId,
    pub input: bool,
    pub index: usize,
}
