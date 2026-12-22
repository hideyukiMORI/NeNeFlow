use crate::ElementId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataTarget {
    Object(ElementId),
    Store(Option<ElementId>),
}

impl DataTarget {
    pub fn is_object(&self) -> bool {
        match self {
            Self::Object(_) => true,
            Self::Store(_) => false,
        }
    }
}
