use super::{XmlRejection, attribute};
use alloc::string::String;
use xml::attribute::OwnedAttribute;
use xml::common::TextPosition;

pub(super) struct Connection {
    pub(super) source: String,
    pub(super) target: String,
    pub(super) position: TextPosition,
}

impl Connection {
    pub(super) fn read(
        attrs: &[OwnedAttribute],
        position: TextPosition,
    ) -> Result<Self, XmlRejection> {
        Ok(Self {
            source: attribute(attrs, "sourceRef")
                .ok_or(XmlRejection::MissingSource)?
                .into(),
            target: attribute(attrs, "targetRef")
                .ok_or(XmlRejection::MissingTarget)?
                .into(),
            position,
        })
    }
}
