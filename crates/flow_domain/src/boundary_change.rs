use crate::ElementId;

#[derive(Debug)]
pub enum BoundaryChange<'a> {
    AttachMessage {
        activity: &'a ElementId,
        interrupt: bool,
    },
    SetInterrupting {
        id: &'a ElementId,
        interrupt: bool,
    },
}
