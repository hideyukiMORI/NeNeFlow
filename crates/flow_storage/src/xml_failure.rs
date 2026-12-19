use crate::XmlRejection;
use xml::common::TextPosition;

#[derive(Debug, PartialEq, Eq)]
pub struct XmlFailure {
    reason: XmlRejection,
    position: TextPosition,
}

impl XmlFailure {
    pub(crate) fn at(reason: XmlRejection, position: TextPosition) -> Self {
        Self { reason, position }
    }

    pub fn reason(&self) -> &XmlRejection {
        &self.reason
    }

    pub fn line(&self) -> u64 {
        self.position.row() + 1
    }

    pub fn column(&self) -> u64 {
        self.position.column() + 1
    }
}
