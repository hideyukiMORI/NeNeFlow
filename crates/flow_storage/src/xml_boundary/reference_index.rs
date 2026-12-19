mod connection;
mod edge;
mod shape;
use shape::Shape;
mod gateway;
use edge::Edge;
use flow_domain::{ElementId, FlowNode, NodeKind, Process};
use gateway::Gateway;
mod element;

use super::{MODEL, StartTag, XmlFailure, XmlRejection};
use alloc::{collections::BTreeMap, string::String, vec::Vec};
use connection::Connection;
use element::Element;
use xml::{attribute::OwnedAttribute, common::TextPosition};

pub(super) struct ReferenceIndex {
    ids: BTreeMap<ElementId, Element>,
    process_id: Option<ElementId>,
    default_language: Option<String>,
    flow_depth: Option<usize>,
    condition_depth: Option<usize>,
    nodes: Vec<FlowNode>,
    pending: Vec<Connection>,
    process: Option<usize>,
    seen: bool,
    model: usize,
    extensions: usize,
    diagram: usize,
    edge: Option<Edge>,
    shape: Option<Shape>,
    shapes: BTreeMap<ElementId, Shape>,
    edges: BTreeMap<ElementId, Edge>,
    gateways: BTreeMap<ElementId, Gateway>,
    open_gateway: Option<ElementId>,
}

impl ReferenceIndex {
    pub(super) fn new() -> Self {
        Self {
            ids: BTreeMap::new(),
            process_id: None,
            default_language: None,
            flow_depth: None,
            condition_depth: None,
            nodes: Vec::new(),
            pending: Vec::new(),
            process: None,
            seen: false,
            model: 0,
            extensions: 0,
            diagram: 0,
            edge: None,
            shape: None,
            shapes: BTreeMap::new(),
            edges: BTreeMap::new(),
            gateways: BTreeMap::new(),
            open_gateway: None,
        }
    }

    fn count_unsupported(&mut self, tag: &StartTag<'_>) {
        let name = tag.name;
        match (name.namespace.as_deref(), name.local_name.as_str()) {
            (
                Some(MODEL),
                "definitions"
                | "process"
                | "startEvent"
                | "endEvent"
                | "exclusiveGateway"
                | "task"
                | "sequenceFlow"
                | "conditionExpression"
                | "extensionElements",
            ) => {}
            (Some(MODEL), "outgoing") if self.open_gateway.is_some() => {}
            (Some(MODEL), _) => self.model += 1,
            (Some(edge::BPMNDI), "BPMNDiagram" | "BPMNPlane" | "BPMNEdge" | "BPMNShape") => {}
            (Some(shape::DC), "Bounds")
                if self
                    .shape
                    .as_ref()
                    .is_some_and(|s| s.depth + 1 == tag.depth) => {}
            (Some(edge::DI), "waypoint") if self.edge.is_some() => {}
            (Some(edge::BPMNDI | edge::DI | shape::DC), _) => self.diagram += 1,
            _ => self.extensions += 1,
        }
    }

    pub(super) fn record(&mut self, tag: StartTag<'_>) -> Result<(), XmlRejection> {
        self.count_unsupported(&tag);
        if self.condition_depth.is_some() {
            return Err(XmlRejection::NestedCondition);
        }
        if let Some(gateway) = self.active_gateway() {
            gateway.start(&tag)?;
        }
        if Shape::starts(&tag) {
            if self.shape.is_some() || self.edge.is_some() {
                return Err(XmlRejection::InvalidShape);
            }
            self.shape = Some(Shape::read(&tag)?);
            return Ok(());
        }
        if let Some(shape) = &mut self.shape {
            shape.child(&tag)?;
        }
        if Edge::starts(&tag) {
            if self.edge.is_some() || self.shape.is_some() {
                return Err(XmlRejection::InvalidEdge);
            }
            self.edge = Some(Edge::read(&tag)?);
            return Ok(());
        }
        if let Some(edge) = &mut self.edge {
            edge.child(&tag)?;
        }
        if tag.name.namespace.as_deref() != Some(MODEL) {
            return Ok(());
        }
        self.model_element(tag)
    }

    fn model_element(&mut self, tag: StartTag<'_>) -> Result<(), XmlRejection> {
        let local = tag.name.local_name.as_str();
        let kind = Element::named(local);
        let id = self.register(tag.attrs, kind)?;
        if tag.depth == 1 {
            self.default_language = attribute(tag.attrs, "expressionLanguage").map(String::from);
        }
        if local == "process" {
            if self.seen || tag.depth != 2 {
                return Err(XmlRejection::ProcessCount);
            }
            self.seen = true;
            self.process = Some(tag.depth);
            self.process_id = id;
            return Ok(());
        }
        if local == "conditionExpression" {
            return self.begin_condition(tag);
        }
        if !matches!(kind, Element::Other) {
            if self.process != Some(tag.depth - 1) {
                return Err(XmlRejection::OutsideProcess);
            }
            let id = id.ok_or(XmlRejection::InvalidId)?;
            if let Element::Node(node_kind) = kind {
                self.nodes.push(FlowNode::new(
                    id.clone(),
                    node_kind,
                    attribute(tag.attrs, "name").map(String::from),
                ));
            }
            if matches!(kind, Element::Node(NodeKind::Exclusive)) {
                self.gateways
                    .insert(id.clone(), Gateway::read(tag.attrs, tag.position)?);
                self.open_gateway = Some(id);
                return Ok(());
            }
            if matches!(kind, Element::Flow) {
                self.pending
                    .push(Connection::read(id, tag.attrs, tag.position)?);
                self.flow_depth = Some(tag.depth);
            }
        }
        Ok(())
    }

    fn register(
        &mut self,
        attrs: &[OwnedAttribute],
        kind: Element,
    ) -> Result<Option<ElementId>, XmlRejection> {
        let id = attribute(attrs, "id")
            .map(ElementId::parse)
            .transpose()
            .map_err(|_| XmlRejection::InvalidId)?;
        if let Some(value) = &id
            && self.ids.insert(value.clone(), kind).is_some()
        {
            return Err(XmlRejection::DuplicateId);
        }
        Ok(id)
    }

    fn begin_condition(&mut self, tag: StartTag<'_>) -> Result<(), XmlRejection> {
        if self.flow_depth != Some(tag.depth - 1) {
            return Err(XmlRejection::MisplacedCondition);
        }
        self.pending
            .last_mut()
            .ok_or(XmlRejection::MisplacedCondition)?
            .begin(tag.attrs)?;
        self.condition_depth = Some(tag.depth);
        Ok(())
    }

    fn active_gateway(&mut self) -> Option<&mut Gateway> {
        self.gateways.get_mut(self.open_gateway.as_ref()?)
    }

    pub(super) fn text(&mut self, value: &str) {
        if let Some(gateway) = self.active_gateway() {
            gateway.append(value);
        }
        if self.condition_depth.is_some()
            && let Some(flow) = self.pending.last_mut()
        {
            flow.append(value);
        }
    }
    pub(super) fn close(&mut self, depth: usize) -> Result<(), XmlRejection> {
        if depth == 4
            && let Some(gateway) = self.active_gateway()
        {
            gateway.end()?;
        }
        if depth == 3 {
            self.open_gateway = None;
        }
        if let Some(shape) = self.shape.take_if(|s| s.depth == depth)
            && self.shapes.insert(shape.id.clone(), shape).is_some()
        {
            return Err(XmlRejection::DuplicateShape);
        }
        if let Some(edge) = self.edge.take_if(|edge| edge.depth == depth)
            && self.edges.insert(edge.id.clone(), edge).is_some()
        {
            return Err(XmlRejection::DuplicateEdge);
        }
        if self.flow_depth == Some(depth) {
            self.flow_depth = None;
        }
        if self.condition_depth == Some(depth) {
            self.condition_depth = None;
        }
        if self.process == Some(depth) {
            self.process = None;
        }
        Ok(())
    }

    fn resolve_nodes(
        &mut self,
        request: &flow_review::ReviewRequest,
        position: TextPosition,
    ) -> Result<Vec<FlowNode>, XmlFailure> {
        let mut nodes = Vec::with_capacity(self.nodes.len());
        for node in self.nodes.drain(..) {
            check_request(request, position)?;
            nodes.push(match self.shapes.remove(node.id()) {
                Some(shape) => node.with_bounds(
                    shape
                        .bounds
                        .ok_or(XmlFailure::at(XmlRejection::InvalidBounds, shape.position))?,
                ),
                None => node,
            });
        }
        for shape in self.shapes.values() {
            check_request(request, position)?;
            if !matches!(self.ids.get(&shape.id), Some(Element::Other)) {
                return Err(XmlFailure::at(XmlRejection::InvalidShape, shape.position));
            }
            self.diagram += 1;
        }
        Ok(nodes)
    }

    pub(super) fn finish(
        mut self,
        request: &flow_review::ReviewRequest,
        position: TextPosition,
    ) -> Result<Process, XmlFailure> {
        if !self.seen {
            return Err(XmlFailure::at(XmlRejection::ProcessCount, position));
        }
        let nodes = self.resolve_nodes(request, position)?;
        let mut flows = Vec::with_capacity(self.pending.len());
        for flow in self.pending {
            check_request(request, position)?;
            if !matches!(
                self.ids.get(&flow.source),
                Some(Element::Node(
                    NodeKind::Start | NodeKind::Task | NodeKind::Exclusive
                ))
            ) {
                return Err(XmlFailure::at(XmlRejection::InvalidSource, flow.position));
            }
            if !matches!(
                self.ids.get(&flow.target),
                Some(Element::Node(
                    NodeKind::End | NodeKind::Task | NodeKind::Exclusive
                ))
            ) {
                return Err(XmlFailure::at(XmlRejection::InvalidTarget, flow.position));
            }
            let gateway = self.gateways.get_mut(&flow.source);
            let parsed = flow.into_flow(gateway)?;
            flows.push(match self.edges.remove(parsed.id()) {
                Some(edge) => parsed.with_layout(edge.layout()?),
                None => parsed,
            });
        }
        if let Some(edge) = self.edges.into_values().next() {
            return Err(XmlFailure::at(XmlRejection::InvalidEdge, edge.position));
        }
        for gateway in self.gateways.into_values() {
            check_request(request, position)?;
            gateway.finish()?;
        }
        Ok(Process::new(self.process_id, self.default_language, flows)
            .with_nodes(nodes)
            .with_unsupported(self.model, self.extensions, self.diagram))
    }
}

fn attribute<'a>(attrs: &'a [OwnedAttribute], local: &str) -> Option<&'a str> {
    attrs
        .iter()
        .find(|a| a.name.namespace.is_none() && a.name.local_name == local)
        .map(|a| a.value.as_str())
}

fn check_request(
    request: &flow_review::ReviewRequest,
    position: TextPosition,
) -> Result<(), XmlFailure> {
    if request.is_cancelled() {
        return Err(XmlFailure::at(XmlRejection::Cancelled, position));
    }
    Ok(())
}
