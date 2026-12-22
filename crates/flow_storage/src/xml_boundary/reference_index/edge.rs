use super::{StartTag, XmlFailure, XmlRejection, attribute};
use alloc::{collections::BTreeMap, string::String, vec::Vec};
use flow_domain::{EdgeLayout, ElementId, Waypoint};
use xml::common::TextPosition;

use crate::xml_boundary::{BPMNDI, DI};

pub(super) struct Edge {
    pub(super) id: ElementId,
    pub(super) position: TextPosition,
    pub(super) depth: usize,
    points: Vec<Waypoint>,
    source: Option<String>,
    target: Option<String>,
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
            source: attribute(tag.attrs, "sourceElement").map(String::from),
            target: attribute(tag.attrs, "targetElement").map(String::from),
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

    pub(super) fn matches(
        &self,
        flow: &super::Connection,
        shapes: &BTreeMap<ElementId, super::Shape>,
    ) -> bool {
        let resolves = |value: Option<&str>, key: &ElementId| {
            value.is_none_or(|id| {
                let mut chars = id.chars();
                !id.contains(':')
                    && chars.next().is_some_and(xml::common::is_name_start_char)
                    && chars.all(xml::common::is_name_char)
                    && shapes.get(key).and_then(|s| s.diagram_id.as_deref()) == Some(id)
            })
        };
        resolves(self.source.as_deref(), &flow.source)
            && resolves(self.target.as_deref(), &flow.target)
    }

    pub(super) fn attach(
        self,
        flow: flow_domain::SequenceFlow,
    ) -> Result<flow_domain::SequenceFlow, XmlFailure> {
        let flow = flow.with_shape_refs(self.source.is_some(), self.target.is_some());
        Ok(flow.with_layout(self.layout()?))
    }

    fn layout(self) -> Result<EdgeLayout, XmlFailure> {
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
