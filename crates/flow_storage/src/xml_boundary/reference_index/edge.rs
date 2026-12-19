use super::{StartTag, XmlFailure, XmlRejection, attribute};
use alloc::vec::Vec;
use flow_domain::{EdgeLayout, ElementId, Waypoint};
use xml::common::TextPosition;

pub(super) const BPMNDI: &str = "http://www.omg.org/spec/BPMN/20100524/DI";
pub(super) const DI: &str = "http://www.omg.org/spec/DD/20100524/DI";

pub(super) struct Edge {
    pub(super) id: ElementId,
    pub(super) position: TextPosition,
    pub(super) depth: usize,
    points: Vec<Waypoint>,
}

impl Edge {
    pub(super) fn starts(tag: &StartTag<'_>) -> bool {
        tag.name.namespace.as_deref() == Some(BPMNDI) && tag.name.local_name == "BPMNEdge"
    }

    pub(super) fn read(tag: &StartTag<'_>) -> Result<Self, XmlRejection> {
        let id = attribute(tag.attrs, "bpmnElement").ok_or(XmlRejection::InvalidEdge)?;
        Ok(Self {
            id: ElementId::parse(id).map_err(|_| XmlRejection::InvalidEdge)?,
            position: tag.position,
            depth: tag.depth,
            points: Vec::new(),
        })
    }

    pub(super) fn child(&mut self, tag: &StartTag<'_>) -> Result<(), XmlRejection> {
        if tag.name.namespace.as_deref() == Some(DI) && tag.name.local_name == "waypoint" {
            if tag.depth != self.depth + 1 {
                return Err(XmlRejection::InvalidWaypoint);
            }
            let x = coordinate(tag, "x")?;
            let y = coordinate(tag, "y")?;
            self.points
                .push(Waypoint::new(x, y).map_err(|_| XmlRejection::InvalidWaypoint)?);
        }
        Ok(())
    }

    pub(super) fn layout(self) -> Result<EdgeLayout, XmlFailure> {
        EdgeLayout::new(self.points)
            .map_err(|_| XmlFailure::at(XmlRejection::InvalidWaypoint, self.position))
    }
}

pub(super) fn coordinate(tag: &StartTag<'_>, name: &str) -> Result<f64, XmlRejection> {
    attribute(tag.attrs, name)
        .ok_or(XmlRejection::InvalidWaypoint)?
        .trim()
        .parse()
        .map_err(|_| XmlRejection::InvalidWaypoint)
}
