use flow_domain::{DuplicateId, InvalidId, LayoutRejection};

#[derive(Debug, PartialEq, Eq)]
pub enum EditRejection {
    EmptyName,
    InvalidLayout(LayoutRejection),
    InvalidId(InvalidId),
    DuplicateId(DuplicateId),
    IdExhausted,
}
