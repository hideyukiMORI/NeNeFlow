mod artifact;
mod calls;
mod data;
mod data_links;
mod declarations;
mod lane_set;
mod links;
mod note;
mod pages;
mod scopes;
pub(super) use pages::Pages;
mod styles;
use lane_set::LaneSet;
pub(crate) use styles::FLAGS;
mod connection;
mod edge;
mod shape;
use shape::Shape;
mod outgoing_rules;
use edge::Edge;
use flow_domain::{ElementId, FlowNode, NodeKind, Process};
use outgoing_rules::OutgoingRules;
mod element;

use super::{
    END, GATEWAY, MANUAL_TASK, MODEL, PARALLEL, SERVICE_TASK, START, StartTag, TASK, USER_TASK,
    XmlFailure, XmlRejection,
};
use alloc::{collections::BTreeMap, string::String, vec::Vec};
use connection::Connection;
use element::Element;
use xml::{attribute::OwnedAttribute, common::TextPosition};

pub(super) struct ReferenceIndex {
    calls: calls::Calls,
    scopes: scopes::Scopes,
    lanes: LaneSet,
    owners: BTreeMap<usize, ElementId>,
    notes: BTreeMap<ElementId, Vec<flow_domain::Documentation>>,
    note: Option<note::Note>,
    before_roots: Vec<flow_domain::RootDefinition>,
    after_roots: Vec<flow_domain::RootDefinition>,
    in_category: bool,
    in_store: bool,
    artifacts: Vec<artifact::Pending>,
    data: Vec<data::Pending>,
    open_data: Option<data::Pending>,
    data_links: data_links::DataLinks,
    annotation: bool,
    annotation_text: bool,
    links: links::Links,
    ids: BTreeMap<ElementId, Element>,
    process_id: Option<ElementId>,
    definitions: flow_domain::Definitions,
    diagram_info: Option<flow_domain::DiagramInfo>,
    awaiting_subplane: bool,
    subplane: Option<ElementId>,
    process_name: Option<String>,
    sub: Vec<(ElementId, bool)>,
    default_language: Option<String>,
    flow_depth: Option<usize>,
    event_depth: Option<usize>,
    event_text: Option<flow_domain::EventExpression>,
    script_text: Option<(usize, String)>,
    condition_depth: Option<usize>,
    nodes: Vec<FlowNode>,
    pending: Vec<Connection>,
    process: Option<usize>,
    seen: bool,
    collaborating: bool,
    local: Option<ElementId>,
    local_name: Option<String>,
    collaboration: Option<(ElementId, bool)>,
    declarations: alloc::collections::BTreeSet<flow_domain::Declaration>,
    model: usize,
    extensions: usize,
    diagram: usize,
    edge: Option<Edge>,
    shape: Option<Shape>,
    shapes: BTreeMap<ElementId, Shape>,
    declaration_order: Vec<ElementId>,
    plane: Vec<ElementId>,
    style: Option<ElementId>,
    styles: Vec<flow_domain::LabelStyle>,
    label: Option<(usize, ElementId)>,
    labels: BTreeMap<ElementId, flow_domain::Label>,
    edges: BTreeMap<ElementId, Edge>,
    outgoing_rules: BTreeMap<ElementId, OutgoingRules>,
    open_gateway: Option<ElementId>,
}

impl ReferenceIndex {
    pub(super) fn new() -> Self {
        Self {
            calls: calls::Calls::new(),
            scopes: scopes::Scopes::new(),
            lanes: LaneSet::new(),
            owners: BTreeMap::new(),
            notes: BTreeMap::new(),
            note: None,
            before_roots: Vec::new(),
            after_roots: Vec::new(),
            in_category: false,
            in_store: false,
            artifacts: Vec::new(),
            data: Vec::new(),
            open_data: None,
            data_links: data_links::DataLinks::new(),
            annotation: false,
            annotation_text: false,
            links: links::Links::new(),
            ids: BTreeMap::new(),
            process_id: None,
            definitions: flow_domain::Definitions::new(None, None, None, None),
            diagram_info: None,
            awaiting_subplane: false,
            subplane: None,
            process_name: None,
            sub: Vec::new(),
            default_language: None,
            flow_depth: None,
            event_depth: None,
            event_text: None,
            script_text: None,
            condition_depth: None,
            nodes: Vec::new(),
            pending: Vec::new(),
            process: None,
            seen: false,
            collaborating: false,
            local: None,
            local_name: None,
            collaboration: None,
            declarations: alloc::collections::BTreeSet::new(),
            model: 0,
            extensions: 0,
            diagram: 0,
            edge: None,
            shape: None,
            shapes: BTreeMap::new(),
            declaration_order: Vec::new(),
            plane: Vec::new(),
            style: None,
            styles: Vec::new(),
            label: None,
            labels: BTreeMap::new(),
            edges: BTreeMap::new(),
            outgoing_rules: BTreeMap::new(),
            open_gateway: None,
        }
    }

    fn begin_diagram(&mut self, tag: &StartTag<'_>) {
        if self.diagram_info.is_some() {
            if self.subplane.is_some() || self.awaiting_subplane {
                self.diagram += 1;
            } else {
                self.awaiting_subplane = true;
            }
            return;
        }
        let value = |key| attribute(tag.attrs, key).map(String::from);
        self.diagram_info = flow_domain::DiagramInfo::new(
            value("name"),
            value("documentation"),
            value("resolution"),
        );
        if self.diagram_info.is_none() {
            self.diagram += 1;
        }
    }
    fn count_unsupported(&mut self, tag: &StartTag<'_>) {
        self.scopes.record(tag);
        let name = tag.name;
        match (name.namespace.as_deref(), name.local_name.as_str()) {
            (
                Some(MODEL),
                "definitions"
                | "process"
                | "collaboration"
                | "participant"
                | "messageFlow"
                | "callActivity"
                | super::BOUNDARY
                | super::CATCH
                | super::THROW
                | START
                | END
                | GATEWAY
                | super::INCLUSIVE
                | PARALLEL
                | super::EVENT_GATEWAY
                | super::SUB_PROCESS
                | TASK
                | USER_TASK
                | SERVICE_TASK
                | MANUAL_TASK
                | super::BUSINESS_RULE_TASK
                | super::SCRIPT_TASK
                | super::SEND_TASK
                | super::RECEIVE_TASK
                | "sequenceFlow"
                | "conditionExpression"
                | "extensionElements",
            ) => {}
            (Some(MODEL), "outgoing") if self.open_gateway.is_some() => {}
            (Some(MODEL), "group" | "association" | "textAnnotation" | "text") => {
                if self.record_artifact(tag).is_none() {
                    self.model += 1;
                }
            }
            (Some(MODEL), _) => self.model += 1,
            (Some(super::BPMNDI), "BPMNDiagram") if tag.depth == 2 => self.begin_diagram(tag),
            (Some(super::BPMNDI), "BPMNPlane") if tag.depth == 3 && self.awaiting_subplane => {
                self.awaiting_subplane = false;
                self.subplane =
                    attribute(tag.attrs, "bpmnElement").and_then(|s| ElementId::parse(s).ok());
                if self.subplane.is_none() {
                    self.diagram += 1;
                }
            }
            (Some(super::BPMNDI), "BPMNPlane" | "BPMNEdge" | "BPMNShape") => {}
            (Some(super::DC), "Bounds")
                if self
                    .shape
                    .as_ref()
                    .is_some_and(|s| s.depth + 1 == tag.depth) => {}
            (Some(super::DI), "waypoint") if self.edge.is_some() => {}
            (Some(super::BPMNDI | super::DI | super::DC), _) => self.diagram += 1,
            _ => self.extensions += 1,
        }
    }

    fn record_label(&mut self, tag: &StartTag<'_>) -> Result<bool, XmlRejection> {
        let kind = (tag.name.namespace.as_deref(), tag.name.local_name.as_str());
        if let Some((depth, id)) = &self.label
            && tag.depth == depth + 1
            && kind == (Some(super::DC), "Bounds")
        {
            let [x, y, w, h] = Shape::dimensions(tag)?;
            let position = flow_domain::LabelPosition::new(x, y, w, h)
                .map_err(|_| XmlRejection::InvalidBounds)?;
            let label = self.labels.get_mut(id).ok_or(XmlRejection::InvalidBounds)?;
            if label.position.replace(position).is_some() {
                return Err(XmlRejection::InvalidBounds);
            }
            return Ok(true);
        }
        if kind != (Some(super::BPMNDI), "BPMNLabel") {
            return Ok(false);
        }
        let owner = self
            .shape
            .as_ref()
            .map(|s| (s.depth, &s.id))
            .or_else(|| self.edge.as_ref().map(|e| (e.depth, &e.id)));
        if let Some((depth, id)) = owner
            && tag.depth == depth + 1
        {
            let key = id.clone();
            let style = attribute(tag.attrs, "labelStyle")
                .map(ElementId::parse)
                .transpose()
                .map_err(|_| XmlRejection::InvalidId)?;
            let id = self.register(tag.attrs, Element::Other)?;
            let label = flow_domain::Label {
                id,
                position: None,
                style,
            };
            if self.labels.insert(key.clone(), label).is_some() {
                return Err(XmlRejection::InvalidBounds);
            }
            self.label = Some((tag.depth, key));
            return Ok(true);
        }
        Ok(false)
    }
    pub(super) fn record(&mut self, tag: StartTag<'_>) -> Result<(), XmlRejection> {
        if let Some(item) = &mut self.open_data
            && item.child(&tag).is_none()
        {
            self.open_data = None;
        }
        self.data_links.child(&tag);
        if self.start_note(&tag)? {
            return Ok(());
        }
        if !self.links.start(&tag, self.open_gateway.is_some())?
            && !self.record_label(&tag)?
            && !self.record_style(&tag)?
        {
            self.count_unsupported(&tag);
        }
        if self.condition_depth.is_some() {
            return Err(XmlRejection::NestedCondition);
        }
        let node_depth = 3 + self.sub.len();
        if let Some(gateway) = self.active_gateway() {
            gateway.start(&tag, node_depth)?;
        }
        if Shape::starts(&tag) {
            if self.shape.is_some() || self.edge.is_some() {
                return Err(XmlRejection::InvalidShape);
            }
            let shape = Shape::read(&tag)?;
            self.plane.push(shape.id.clone());
            self.shape = Some(shape);
            return Ok(());
        }
        if let Some(shape) = &mut self.shape {
            shape.child(&tag)?;
        }
        if Edge::starts(&tag) {
            if self.edge.is_some() || self.shape.is_some() {
                return Err(XmlRejection::InvalidEdge);
            }
            let edge = Edge::read(&tag)?;
            self.plane.push(edge.id.clone());
            self.edge = Some(edge);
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
        self.declaration(&tag);
        if matches!(local, "messageFlow" | "participant") {
            return self.participant(&tag);
        }
        let kind = Element::named(local);
        let id = self.register(tag.attrs, kind)?;
        self.calls.record(&tag, id.as_ref())?;
        if local == "collaboration" && tag.depth == 2 {
            self.collaborating = true;
            self.collaboration = id.clone().map(|key| (key, !self.seen));
        }
        if self.process.is_some() {
            self.lanes
                .record(&tag, id.as_ref(), self.process_id.as_ref());
        }
        if tag.depth == 1 {
            let value = |key| attribute(tag.attrs, key).map(String::from);
            let modeler = |key: &str| {
                tag.attrs
                    .iter()
                    .find(|a| {
                        a.name.namespace.as_deref() == Some(super::MODELER)
                            && a.name.local_name == key
                    })
                    .map(|a| a.value.clone())
            };
            self.default_language = value("expressionLanguage");
            self.definitions = flow_domain::Definitions::new(
                id.clone(),
                value("name"),
                value("exporter"),
                value("exporterVersion"),
            )
            .with_execution_platform(
                modeler("executionPlatform"),
                modeler("executionPlatformVersion"),
            );
        }
        if local == "process" {
            return self.begin_process(&tag, id);
        }
        if local == "conditionExpression" {
            return self.begin_condition(tag);
        }
        if self.record_store(&tag, id.as_ref()).is_some()
            || self.record_root(&tag, id.as_ref()).is_some()
            || self.record_data(&tag, id.as_ref()).is_some()
        {
            return Ok(());
        }
        self.process_child(tag, kind, id)
    }

    fn start_event_text(&mut self, tag: &StartTag<'_>, id: Option<&ElementId>) {
        use flow_domain::EventExpressionKind;
        let kind = match tag.name.local_name.as_str() {
            super::EVENT_CONDITION => EventExpressionKind::Condition,
            super::DATE => EventExpressionKind::Date,
            super::DURATION => EventExpressionKind::Duration,
            super::CYCLE => EventExpressionKind::Cycle,
            _ => return,
        };
        self.event_text = Some(flow_domain::EventExpression {
            kind,
            id: id.cloned(),
            text: String::new(),
            language: attribute(tag.attrs, "language").map(String::from),
            formal: tag.attrs.iter().any(|a| {
                a.name.namespace.as_deref() == Some(super::XSI) && a.name.local_name == "type"
            }),
        });
    }
    fn close_event_expression(&mut self, depth: usize) {
        if self.event_depth == Some(depth) {
            self.event_depth = None;
        } else if self.event_depth == Some(depth - 1)
            && let Some(expr) = self.event_text.take()
            && self
                .nodes
                .last_mut()
                .is_some_and(|n| n.set_event_expression(expr))
        {
            self.model -= 1;
        }
    }
    fn record_node_child(&mut self, tag: &StartTag<'_>, id: Option<&ElementId>) {
        if self.event_depth == Some(tag.depth - 1) {
            self.start_event_text(tag, id);
            return;
        }
        let Some(node) = self.nodes.last_mut() else {
            return;
        };
        if self.owners.get(&(tag.depth - 1)) != Some(node.id()) {
            return;
        }
        if node.kind().is_task() {
            self.data_links
                .start(tag, id, (node, self.scopes.ordinal()));
        }
        if tag.name.local_name == "script" && node.kind() == NodeKind::ScriptTask && id.is_none() {
            self.script_text = Some((tag.depth, String::new()));
            return;
        }
        let recognized = match tag.name.local_name.as_str() {
            super::STANDARD_LOOP | super::MULTI_LOOP => {
                activity_loop(tag, id).is_some_and(|value| node.define_loop(value))
            }
            super::ERROR_EVENT => attribute(tag.attrs, "errorRef")
                .map(ElementId::parse)
                .transpose()
                .is_ok_and(|reference| node.define_error(id.cloned(), reference)),
            super::SIGNAL_EVENT => attribute(tag.attrs, "signalRef")
                .map(ElementId::parse)
                .transpose()
                .is_ok_and(|reference| node.define_signal(id.cloned(), reference)),
            super::ESCALATION_EVENT => attribute(tag.attrs, "escalationRef")
                .map(ElementId::parse)
                .transpose()
                .is_ok_and(|reference| node.define_escalation(id.cloned(), reference)),
            super::LINK_EVENT => {
                attribute(tag.attrs, "name").is_some_and(|name| node.define_link(id.cloned(), name))
            }
            super::CONDITIONAL_EVENT => node.define_conditional(id.cloned()),
            super::TIMER_EVENT => node.define_timer(id.cloned()),
            super::TERMINATE_EVENT => node.define_terminate(id.cloned()),
            super::MESSAGE_EVENT => attribute(tag.attrs, "messageRef")
                .map(ElementId::parse)
                .transpose()
                .is_ok_and(|reference| node.define_message(id.cloned(), reference)),
            _ => false,
        };
        if recognized {
            if node.kind().is_timer() || node.kind().is_conditional_event() {
                self.event_depth = Some(tag.depth);
            }
            self.ids
                .insert(node.id().clone(), Element::Node(node.kind()));
            self.model -= 1;
        }
    }

    fn parent_id(&self) -> Option<ElementId> {
        self.sub.last().map(|(id, _)| id.clone())
    }
    fn start_interrupting(&self, tag: &StartTag<'_>) -> Result<Option<bool>, XmlRejection> {
        if tag.name.local_name != super::START || !self.sub.last().is_some_and(|(_, event)| *event)
        {
            return Ok(None);
        }
        attribute(tag.attrs, "isInterrupting")
            .map(str::parse)
            .transpose()
            .map_err(|_| XmlRejection::InvalidTarget)
    }

    fn process_child(
        &mut self,
        tag: StartTag<'_>,
        kind: Element,
        id: Option<ElementId>,
    ) -> Result<(), XmlRejection> {
        self.record_node_child(&tag, id.as_ref());
        if kind.is_flow_element() {
            if self.process.is_none() || tag.depth != 3 + self.sub.len() {
                return Err(XmlRejection::OutsideProcess);
            }
            let id = id.ok_or(XmlRejection::InvalidId)?;
            self.owners.insert(tag.depth, id.clone());
            self.declaration_order.push(id.clone());
            if let Element::Node(node_kind) = kind {
                self.links.enter(&id, tag.depth);
                self.nodes.push(
                    FlowNode::from_bpmn(
                        id.clone(),
                        node_kind,
                        attribute(tag.attrs, "name").map(String::from),
                    )
                    .with_attachment(attachment(&tag)?)
                    .with_start_interrupting(self.start_interrupting(&tag)?)
                    .with_implementation(attribute(tag.attrs, "implementation"))
                    .with_script_format(attribute(tag.attrs, "scriptFormat"))
                    .with_task_message(
                        attribute(tag.attrs, "messageRef")
                            .and_then(|raw| ElementId::parse(raw).ok()),
                        attribute(tag.attrs, "instantiate") == Some("false"),
                    )
                    .with_direction(declarations::direction(&tag))
                    .with_subprocess_trigger(declarations::trigger(&tag))
                    .with_activity_defaults(
                        super::ACTIVITY_DEFAULTS.map(|(k, v)| attribute(tag.attrs, k) == Some(v)),
                    )
                    .with_parent(self.parent_id()),
                );
                if node_kind == NodeKind::SubProcess {
                    self.sub.push((
                        id.clone(),
                        self.nodes.last().is_some_and(FlowNode::event_subprocess),
                    ));
                }
            }
            if let Element::Node(n) = kind
                && (n.is_conditional_gateway()
                    || (n.is_activity() && attribute(tag.attrs, "default").is_some()))
            {
                self.outgoing_rules.insert(
                    id.clone(),
                    OutgoingRules::read(tag.attrs, tag.position, n.is_activity())?,
                );
                if n.is_conditional_gateway() {
                    self.open_gateway = Some(id);
                }
                return Ok(());
            }
            if matches!(kind, Element::Flow) {
                let mut flow = Connection::read(id, tag.attrs, tag.position)?;
                flow.parent = self.parent_id();
                self.pending.push(flow);
                self.flow_depth = Some(tag.depth);
            }
        }
        Ok(())
    }

    fn participant(&mut self, tag: &StartTag<'_>) -> Result<(), XmlRejection> {
        if !self.collaborating || tag.depth != 3 {
            return Err(XmlRejection::OutsideProcess);
        }
        if tag.name.local_name == "messageFlow" {
            let id = self
                .register(tag.attrs, Element::Flow)?
                .ok_or(XmlRejection::InvalidId)?;
            let mut link = Connection::read(id, tag.attrs, tag.position)?;
            link.message = true;
            link.message_ref =
                attribute(tag.attrs, "messageRef").and_then(|raw| ElementId::parse(raw).ok());
            self.pending.push(link);
        } else if attribute(tag.attrs, "processRef").is_some() {
            let id = self
                .register(tag.attrs, Element::Other)?
                .ok_or(XmlRejection::InvalidId)?;
            self.internal_pool(tag, id);
        } else {
            let id = self
                .register(tag.attrs, Element::Node(NodeKind::Pool))?
                .ok_or(XmlRejection::InvalidId)?;
            self.nodes.push(FlowNode::new(
                id,
                NodeKind::Pool,
                attribute(tag.attrs, "name").map(String::from),
            ));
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

    fn active_gateway(&mut self) -> Option<&mut OutgoingRules> {
        self.outgoing_rules.get_mut(self.open_gateway.as_ref()?)
    }

    pub(super) fn text(&mut self, value: &str) {
        if self.open_data.is_some() && !value.trim_matches([' ', '\t', '\r', '\n']).is_empty() {
            self.open_data = None;
        }
        if let Some(text) = self
            .script_text
            .as_mut()
            .map(|(_, s)| s)
            .or_else(|| self.event_text.as_mut().map(|expr| &mut expr.text))
            .or_else(|| self.note.as_mut().map(|note| &mut note.text))
        {
            if text.len() + value.len() <= super::VALUE {
                text.push_str(value);
            } else {
                self.model += 1;
            }
            return;
        }
        if self.annotation_text {
            self.append_annotation(value);
            return;
        }
        self.data_links.text(value);
        self.links.append(value);
        self.lanes.text(value);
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
        if depth == 2 {
            self.collaborating = false;
        }
        self.label.take_if(|(level, _)| *level == depth);
        if depth == 3 && self.style.take().is_some() {
            self.diagram += 1;
        }
        self.annotation &= depth != 3 + self.sub.len();
        self.annotation_text &= depth != 4 + self.sub.len();
        self.in_category &= depth != 2;
        self.in_store &= depth != 2;
        self.close_event_expression(depth);
        if let Some((_, body)) = self.script_text.take_if(|(level, _)| *level == depth)
            && self.nodes.last_mut().is_some_and(|n| n.define_script(body))
        {
            self.model -= 1;
        }
        self.close_note(depth);
        self.close_data(depth);
        self.links.close(depth)?;
        self.lanes.close(depth);
        let node_depth = 3 + self.sub.len();
        if depth == node_depth + 1
            && let Some(gateway) = self.active_gateway()
        {
            gateway.end()?;
        }
        if depth + 1 == node_depth {
            self.sub.pop();
        }
        if depth == node_depth {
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
        cancelled: &dyn Fn() -> bool,
        position: TextPosition,
    ) -> Result<Vec<FlowNode>, XmlFailure> {
        let mut nodes = Vec::with_capacity(self.nodes.len());
        for node in self.nodes.drain(..) {
            check_request(cancelled, position)?;
            let label = self.labels.remove(node.id());
            let node = node.with_label(label);
            nodes.push(match self.shapes.remove(node.id()) {
                Some(shape) => node
                    .with_pool_horizontal(shape.horizontal)
                    .with_explicit_marker(shape.marker)
                    .with_expansion(shape.expanded)
                    .with_bounds(
                        shape
                            .bounds
                            .ok_or(XmlFailure::at(XmlRejection::InvalidBounds, shape.position))?,
                    ),
                None => node,
            });
        }
        for shape in self.shapes.values() {
            check_request(cancelled, position)?;
            if !matches!(self.ids.get(&shape.id), Some(Element::Other)) {
                return Err(XmlFailure::at(XmlRejection::InvalidShape, shape.position));
            }
            self.diagram += 1;
        }
        if nodes.iter().any(|n| n.attachment().is_some()) {
            flow_domain::Attachment::check_hosts(&nodes)
                .map_err(|_| XmlFailure::at(XmlRejection::InvalidTarget, position))?;
        }
        Ok(nodes)
    }

    fn check_edge_shapes(&mut self) {
        self.diagram += self
            .pending
            .iter()
            .filter(|flow| {
                self.edges
                    .get(&flow.id)
                    .is_some_and(|edge| !edge.matches(&flow.source, &flow.target, &self.shapes))
            })
            .count();
    }

    fn take_flows(
        &mut self,
        cancelled: &dyn Fn() -> bool,
        position: TextPosition,
    ) -> Result<Vec<flow_domain::SequenceFlow>, XmlFailure> {
        let mut flows = Vec::with_capacity(self.pending.len());
        for flow in core::mem::take(&mut self.pending) {
            check_request(cancelled, position)?;
            flow.validate(&self.ids, self.scopes.multiple())?;
            let rules = self.outgoing_rules.get_mut(&flow.source);
            let parsed = flow.into_flow(rules)?;
            let label = self.labels.remove(parsed.id());
            let parsed = parsed.with_label(label);
            flows.push(match self.edges.remove(parsed.id()) {
                Some(edge) => edge.attach(parsed)?,
                None => parsed,
            });
        }
        Ok(flows)
    }

    pub(super) fn finish(
        mut self,
        cancelled: &dyn Fn() -> bool,
        position: TextPosition,
    ) -> Result<Process, XmlFailure> {
        self.calls
            .resolve(&mut self.nodes, &mut self.ids, position)?;
        self.resolve_scopes(position)?;
        self.check_edge_shapes();
        let (data, data_links) = self.take_data(cancelled, position)?;
        let artifacts = self.take_artifacts(cancelled, position)?;
        let participant = self.take_participant();
        if participant.as_ref().is_some_and(|p| p.before_process) {
            self.nodes.sort_by_key(|n| n.kind() == NodeKind::Pool);
        }
        self.pending
            .sort_by_key(|f| (f.message, f.parent.is_none()));
        let lanes = self.lanes.resolve(&mut self.shapes, &mut self.labels);
        let nodes = self.resolve_nodes(cancelled, position)?;
        let flows = self.take_flows(cancelled, position)?;
        self.diagram += edge::count_associations(self.edges, &self.ids, cancelled)?;
        for rules in self.outgoing_rules.into_values() {
            check_request(cancelled, position)?;
            rules.finish()?;
        }
        let process = Process::new(self.process_id, self.default_language, flows)
            .with_declarations(self.declarations)
            .with_participant(participant)
            .with_collaboration_scope(self.scopes.review)
            .with_execution_flags(self.scopes.execution)
            .with_documentation(self.notes)
            .with_roots(self.before_roots, self.after_roots)
            .with_artifacts(artifacts)
            .with_data(data)
            .with_styles(self.styles)
            .with_document_info(self.definitions, self.process_name)
            .with_diagram_info(self.diagram_info)
            .with_nodes(nodes)
            .with_model_order(self.declaration_order);
        let process = self.links.attach(process)?;
        let document = lanes
            .and_then(|list| self.lanes.attach(&process, list, &mut self.model))
            .unwrap_or(process);
        let document = document
            .with_properties(self.data_links.properties)
            .with_task_io(self.data_links.specifications)
            .with_data_links(data_links)
            .with_plane_order(self.plane)
            .with_subplane(self.subplane);
        if let Some(scope) = document.collaboration_scope()
            && !document.pool_communication()
        {
            self.model += scope.processes().len();
        }
        Ok(document.with_unsupported(
            self.model,
            self.extensions,
            self.diagram + self.labels.len() + usize::from(self.awaiting_subplane),
        ))
    }
}

fn subject(tag: &StartTag<'_>) -> Option<Option<ElementId>> {
    attribute(tag.attrs, "itemSubjectRef")
        .map(ElementId::parse)
        .transpose()
        .ok()
}

fn attribute<'a>(attrs: &'a [OwnedAttribute], local: &str) -> Option<&'a str> {
    attrs
        .iter()
        .find(|a| a.name.namespace.is_none() && a.name.local_name == local)
        .map(|a| a.value.as_str())
}

fn check_request(cancelled: &dyn Fn() -> bool, position: TextPosition) -> Result<(), XmlFailure> {
    if cancelled() {
        return Err(XmlFailure::at(XmlRejection::Cancelled, position));
    }
    Ok(())
}

fn attachment(tag: &StartTag<'_>) -> Result<Option<flow_domain::Attachment>, XmlRejection> {
    if tag.name.local_name != super::BOUNDARY {
        return Ok(None);
    }
    let value = |key| attribute(tag.attrs, key);
    let activity = ElementId::parse(value("attachedToRef").ok_or(XmlRejection::MissingTarget)?)
        .map_err(|_| XmlRejection::InvalidTarget)?;
    let flag = |key| {
        value(key)
            .map(str::parse)
            .transpose()
            .map_err(|_| XmlRejection::InvalidTarget)
    };
    Ok(Some(flow_domain::Attachment {
        activity,
        cancel: flag("cancelActivity")?,
        parallel: flag("parallelMultiple")?,
    }))
}

fn activity_loop(tag: &StartTag<'_>, id: Option<&ElementId>) -> Option<flow_domain::ActivityLoop> {
    use flow_domain::LoopKind;
    let flag = |name| attribute(tag.attrs, name).map(str::parse).transpose().ok();
    let kind = match tag.name.local_name.as_str() {
        super::STANDARD_LOOP => LoopKind::Standard {
            test_before: flag("testBefore")?,
        },
        super::MULTI_LOOP => LoopKind::MultiInstance {
            sequential: flag("isSequential")?,
        },
        _ => return None,
    };
    Some(flow_domain::ActivityLoop {
        id: id.cloned(),
        kind,
    })
}
