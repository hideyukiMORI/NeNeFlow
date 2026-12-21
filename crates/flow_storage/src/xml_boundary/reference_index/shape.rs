use super::{StartTag, XmlRejection, attribute, edge};
use crate::xml_boundary::{BPMNDI, DC};
use flow_domain::{Bounds, ElementId};
use xml::common::TextPosition;

pub(super) struct Shape {
    pub(super) id: ElementId,
    pub(super) diagram_id: Option<alloc::string::String>,
    pub(super) position: TextPosition,
    pub(super) depth: usize,
    pub(super) expanded: bool,
    pub(super) marker: bool,
    pub(super) bounds: Option<Bounds>,
}

impl Shape {
    pub(super) fn starts(tag: &StartTag<'_>) -> bool {
        tag.name.namespace.as_deref() == Some(BPMNDI) && tag.name.local_name == "BPMNShape"
    }

    pub(super) fn read(tag: &StartTag<'_>) -> Result<Self, XmlRejection> {
        let id = attribute(tag.attrs, "bpmnElement").ok_or(XmlRejection::InvalidShape)?;
        Ok(Self {
            id: ElementId::parse(id).map_err(|_| XmlRejection::InvalidShape)?,
            diagram_id: attribute(tag.attrs, "id").map(Into::into),
            position: tag.position,
            marker: attribute(tag.attrs, "isMarkerVisible") == Some("true"),
            depth: tag.depth,
            expanded: matches!(attribute(tag.attrs, "isExpanded"), Some("true" | "1")),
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
            self.bounds = Some(Self::rectangle(tag)?);
        }
        Ok(())
    }

    pub(super) fn rectangle(tag: &StartTag<'_>) -> Result<Bounds, XmlRejection> {
        let number = |key| edge::coordinate(tag, key).map_err(|_| XmlRejection::InvalidBounds);
        Bounds::new(
            number("x")?,
            number("y")?,
            number("width")?,
            number("height")?,
        )
        .map_err(|_| XmlRejection::InvalidBounds)
    }
}
