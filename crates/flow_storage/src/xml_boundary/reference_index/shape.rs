use super::{StartTag, XmlRejection, attribute, edge};
use crate::xml_boundary::{BPMNDI, DC};
use flow_domain::{Bounds, ElementId};
use xml::common::TextPosition;

pub(super) struct Shape {
    pub(super) id: ElementId,
    pub(super) diagram_id: Option<alloc::string::String>,
    pub(super) position: TextPosition,
    pub(super) depth: usize,
    pub(super) horizontal: Option<bool>,
    pub(super) expanded: Option<bool>,
    pub(super) marker: Option<bool>,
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
            marker: attribute(tag.attrs, "isMarkerVisible").and_then(|v| v.parse().ok()),
            depth: tag.depth,
            horizontal: attribute(tag.attrs, "isHorizontal").and_then(|value| value.parse().ok()),
            expanded: attribute(tag.attrs, "isExpanded").map(|v| v == "true"),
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
            let [x, y, w, h] = Self::dimensions(tag)?;
            self.bounds = Some(Bounds::new(x, y, w, h).map_err(|_| XmlRejection::InvalidBounds)?);
        }
        Ok(())
    }

    pub(super) fn dimensions(tag: &StartTag<'_>) -> Result<[f64; 4], XmlRejection> {
        let number = |key| edge::coordinate(tag, key).map_err(|_| XmlRejection::InvalidBounds);
        Ok([
            number("x")?,
            number("y")?,
            number("width")?,
            number("height")?,
        ])
    }
}
