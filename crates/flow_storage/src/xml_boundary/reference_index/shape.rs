use super::{StartTag, XmlRejection, attribute, edge};
use flow_domain::{Bounds, ElementId};
use xml::common::TextPosition;

pub(super) const DC: &str = "http://www.omg.org/spec/DD/20100524/DC";

pub(super) struct Shape {
    pub(super) id: ElementId,
    pub(super) position: TextPosition,
    pub(super) depth: usize,
    pub(super) bounds: Option<Bounds>,
}

impl Shape {
    pub(super) fn starts(tag: &StartTag<'_>) -> bool {
        tag.name.namespace.as_deref() == Some(edge::BPMNDI) && tag.name.local_name == "BPMNShape"
    }

    pub(super) fn read(tag: &StartTag<'_>) -> Result<Self, XmlRejection> {
        let id = attribute(tag.attrs, "bpmnElement").ok_or(XmlRejection::InvalidShape)?;
        Ok(Self {
            id: ElementId::parse(id).map_err(|_| XmlRejection::InvalidShape)?,
            position: tag.position,
            depth: tag.depth,
            bounds: None,
        })
    }

    pub(super) fn child(&mut self, tag: &StartTag<'_>) -> Result<(), XmlRejection> {
        if tag.depth == self.depth + 1
            && tag.name.namespace.as_deref() == Some(DC)
            && tag.name.local_name == "Bounds"
        {
            if self.bounds.is_some() {
                return Err(XmlRejection::InvalidBounds);
            }
            let number = |key| edge::coordinate(tag, key).map_err(|_| XmlRejection::InvalidBounds);
            self.bounds = Some(
                Bounds::new(
                    number("x")?,
                    number("y")?,
                    number("width")?,
                    number("height")?,
                )
                .map_err(|_| XmlRejection::InvalidBounds)?,
            );
        }
        Ok(())
    }
}
