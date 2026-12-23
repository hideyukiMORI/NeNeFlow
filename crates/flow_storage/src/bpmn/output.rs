use super::{Failure, MAX_BYTES};
use crate::xml_boundary::{
    BPMNDI, DC, DI, END, GATEWAY, MANUAL_TASK, MODEL, PARALLEL, SERVICE_TASK, START, TASK,
    USER_TASK, VALUE,
};
use alloc::{collections::BTreeMap, format, string::String, vec::Vec};
use flow_domain::{
    Condition, Declaration, ElementId, FlowNode, FlowSource, NodeKind, Process, SequenceFlow,
};
use xml::common::{is_name_char, is_name_start_char, is_xml10_char};

pub(super) const VERSION: &str = "urn:neneflow:bpmn:1";
type Written = Result<(), Failure>;
type ShapeRefs<'a> = (Option<&'a ElementId>, Option<&'a ElementId>);

pub(super) struct Output(String);

fn id(value: &ElementId) -> Result<&str, Failure> {
    let text = value.as_str();
    let mut chars = text.chars();
    if text.len() > VALUE {
        return Err(Failure::TooLarge);
    }
    if text.starts_with("FlowDI_")
        || text.contains(':')
        || !chars.next().is_some_and(is_name_start_char)
        || !chars.all(is_name_char)
    {
        return Err(Failure::InvalidId);
    }
    Ok(text)
}

fn event_definition(kind: NodeKind) -> Option<&'static str> {
    if !kind.is_event() {
        return None;
    }
    if kind.is_link() {
        Some(crate::xml_boundary::LINK_EVENT)
    } else if kind.is_conditional_event() {
        Some(crate::xml_boundary::CONDITIONAL_EVENT)
    } else if kind.is_error_event() {
        Some(crate::xml_boundary::ERROR_EVENT)
    } else if kind.is_signal() {
        Some(crate::xml_boundary::SIGNAL_EVENT)
    } else if kind.is_timer() {
        Some(crate::xml_boundary::TIMER_EVENT)
    } else if kind.is_escalation() {
        Some(crate::xml_boundary::ESCALATION_EVENT)
    } else if kind == NodeKind::TerminateEnd {
        Some(crate::xml_boundary::TERMINATE_EVENT)
    } else {
        kind.message_direction()
            .map(|_| crate::xml_boundary::MESSAGE_EVENT)
    }
}

fn node_tag(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::CallActivity(_) => "callActivity",
        NodeKind::SubProcess => crate::xml_boundary::SUB_PROCESS,
        NodeKind::Pool => "participant",
        NodeKind::Task => TASK,
        NodeKind::UserTask => USER_TASK,
        NodeKind::ServiceTask => SERVICE_TASK,
        NodeKind::ReceiveTask => crate::xml_boundary::RECEIVE_TASK,
        NodeKind::SendTask => crate::xml_boundary::SEND_TASK,
        NodeKind::ManualTask => MANUAL_TASK,
        NodeKind::BusinessRuleTask => crate::xml_boundary::BUSINESS_RULE_TASK,
        NodeKind::ScriptTask => crate::xml_boundary::SCRIPT_TASK,
        NodeKind::Boundary(_) => crate::xml_boundary::BOUNDARY,
        NodeKind::Intermediate(event) => {
            if event.catching() {
                crate::xml_boundary::CATCH
            } else {
                crate::xml_boundary::THROW
            }
        }
        NodeKind::Start
        | NodeKind::SignalStart
        | NodeKind::MessageStart
        | NodeKind::ConditionalStart
        | NodeKind::TimerStart => START,
        NodeKind::End
        | NodeKind::SignalEnd
        | NodeKind::MessageEnd
        | NodeKind::ErrorEnd
        | NodeKind::EscalationEnd
        | NodeKind::TerminateEnd => END,
        NodeKind::Exclusive => GATEWAY,
        NodeKind::Inclusive => crate::xml_boundary::INCLUSIVE,
        NodeKind::EventBased => crate::xml_boundary::EVENT_GATEWAY,
        NodeKind::Parallel => PARALLEL,
    }
}

fn horizontal(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => " isHorizontal=\"true\"",
        Some(false) => " isHorizontal=\"false\"",
        None => "",
    }
}

fn shape_id(value: &ElementId) -> Result<String, Failure> {
    Ok(format!("FlowDI_S_{}", id(value)?))
}

impl Output {
    pub(super) fn encode(document: &Process) -> Result<Vec<u8>, Failure> {
        if document.diagrams().any(Process::is_review_only) {
            return Err(Failure::ReviewOnly);
        }
        let limits = document.limits();
        if limits.unsupported_model() != 0
            || limits.extensions() != 0
            || limits.unsupported_diagram() != 0
            || !document.diagrams().all(Process::valid_styles)
        {
            return Err(Failure::UnsupportedFormat);
        }
        document.check_edit_rules().map_err(Failure::Edit)?;
        let mut out = Self(String::new());
        out.header(document)?;
        let (preceding, following) = document.root_definitions();
        out.roots(preceding)?;
        let owner = match document.collaboration_scope() {
            Some(scope) => {
                out.communication(document, scope)?;
                id(scope.id())?
            }
            None => out.single(document)?,
        };
        for page in document.diagrams().skip(1) {
            out.single(page)?;
        }
        out.roots(following)?;
        out.diagram(document, owner, 0)?;
        for (index, page) in document.diagrams().enumerate().skip(1) {
            out.diagram(page, id(page.id().ok_or(Failure::InvalidId)?)?, index)?;
        }
        out.push("</bpmn:definitions>\n")?;
        Ok(out.0.into_bytes())
    }

    fn single<'a>(&mut self, document: &'a Process) -> Result<&'a str, Failure> {
        let key = document.id().ok_or(Failure::InvalidId)?;
        let process = id(key)?;
        let before = document.participant().is_some_and(|p| p.before_process);
        if before {
            self.collaboration(document, Some(process))?;
        }
        self.process(document, (key, document.name(), true), document.model())?;
        if document.participant().is_some() || document.pools().next().is_some() {
            if !before {
                self.collaboration(document, Some(process))?;
            }
            Self::collaboration_id(document)
        } else {
            Ok(process)
        }
    }

    fn communication(&mut self, p: &Process, scope: &flow_domain::CollaborationScope) -> Written {
        if !p.pool_communication()
            || p.declares(Declaration::ProcessTypeNone)
            || p.declares(Declaration::OpenProcess)
            || p.declares(Declaration::EmptyExtensions)
            || p.declares(Declaration::EmptyLaneSet)
        {
            return Err(Failure::UnsupportedFormat);
        }
        let mut groups: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for item in p.model() {
            let owner = scope.owner(item.id()).ok_or(Failure::InvalidId)?;
            groups.entry(owner).or_default().push(item);
        }
        for (i, (key, explicit)) in scope.declarations().enumerate() {
            if scope.position() == i {
                self.collaboration(p, None)?;
            }
            let name = scope
                .processes()
                .get(key)
                .ok_or(Failure::InvalidId)?
                .as_deref();
            self.process(
                p,
                (key, name, explicit),
                groups.remove(key).unwrap_or_default(),
            )?;
        }
        if !groups.is_empty() {
            return Err(Failure::InvalidId);
        }
        if scope.position() == scope.declarations().len() {
            self.collaboration(p, None)?;
        }
        Ok(())
    }

    fn process(
        &mut self,
        document: &Process,
        (process_id, name, explicit): (&ElementId, Option<&str>, bool),
        items: Vec<flow_domain::ModelItem<'_>>,
    ) -> Written {
        let process = id(process_id)?;
        self.push(&format!("  <bpmn:process id=\"{process}\""))?;
        self.optional("name", name)?;
        if document.declares(Declaration::ProcessTypeNone) {
            self.optional("processType", Some("None"))?;
        }
        if document.declares(Declaration::OpenProcess) {
            self.optional("isClosed", Some("false"))?;
        }
        self.optional_bool("isExecutable", explicit.then_some(false))?;
        self.push(">\n")?;
        self.documentation(document.documentation(process_id), "    ")?;
        if document.declares(Declaration::EmptyExtensions) {
            self.push("    <bpmn:extensionElements/>\n")?;
        }
        self.lanes(document)?;
        self.model(document, items)?;
        self.push("  </bpmn:process>\n")
    }

    fn push(&mut self, text: &str) -> Written {
        if text.len() > MAX_BYTES - self.0.len() {
            return Err(Failure::TooLarge);
        }
        self.0.push_str(text);
        Ok(())
    }

    fn value(&mut self, text: &str) -> Written {
        if text.len() > VALUE {
            return Err(Failure::TooLarge);
        }
        if !text.chars().all(is_xml10_char) {
            return Err(Failure::InvalidText);
        }
        // タブも参照表記にし、属性値の空白正規化を避ける。
        for (i, chunk) in text.split('\t').enumerate() {
            if i > 0 {
                self.push("&#x9;")?;
            }
            self.push(&xml::escape::escape_str_attribute(chunk))?;
        }
        Ok(())
    }
    fn optional(&mut self, key: &str, value: Option<&str>) -> Written {
        if let Some(text) = value {
            self.push(&format!(" {key}=\""))?;
            self.value(text)?;
            self.push("\"")?;
        }
        Ok(())
    }
    fn header(&mut self, p: &Process) -> Written {
        self.push("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n")?;
        self.push(&format!(r#"<bpmn:definitions xmlns:bpmn="{MODEL}" xmlns:bpmndi="{BPMNDI}" xmlns:dc="{DC}" xmlns:di="{DI}" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" targetNamespace="{VERSION}""#))?;
        let schema = match (
            p.declares(Declaration::StandardSchema),
            p.declares(Declaration::RelativeSchema),
        ) {
            (true, true) => return Err(Failure::UnsupportedFormat),
            (true, false) => Some(crate::xml_boundary::SCHEMA),
            (false, true) => Some(crate::xml_boundary::RELATIVE_SCHEMA),
            (false, false) => None,
        };
        if p.declares(Declaration::BpsimNamespace) {
            self.optional("xmlns:bpsim", Some(crate::xml_boundary::BPSIM))?;
        }
        self.optional("xsi:schemaLocation", schema)?;
        if p.declares(Declaration::XmlSchemaTypes) {
            self.optional("typeLanguage", Some(crate::xml_boundary::TYPE_LANGUAGE))?;
        }
        self.optional("expressionLanguage", p.expression_language())?;
        let document = p.definitions();
        self.optional("id", document.id().map(id).transpose()?)?;
        self.optional("name", document.name())?;
        self.optional("exporter", document.exporter())?;
        self.optional("exporterVersion", document.exporter_version())?;
        if document.execution_platform().is_some()
            || document.execution_platform_version().is_some()
        {
            self.optional("xmlns:modeler", Some(crate::xml_boundary::MODELER))?;
            self.optional("modeler:executionPlatform", document.execution_platform())?;
            self.optional(
                "modeler:executionPlatformVersion",
                document.execution_platform_version(),
            )?;
        }
        self.push(">\n")
    }

    fn model(&mut self, document: &Process, items: Vec<flow_domain::ModelItem<'_>>) -> Written {
        let mut defaults = BTreeMap::new();
        let mut orders: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for item in &items {
            let flow_domain::ModelItem::Flow(flow) = item else {
                continue;
            };
            if flow.is_default() && defaults.insert(flow.source(), id(flow.id())?).is_some() {
                return Err(Failure::Edit(flow_domain::DiagramRejection::InvalidDefault));
            }
            if let FlowSource::Branch {
                id: source,
                outgoing: Some(rank),
                ..
            } = flow.origin()
            {
                orders
                    .entry(source)
                    .or_default()
                    .push((*rank, id(flow.id())?));
            }
        }
        let mut artifacts: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for artifact in document.artifacts() {
            artifacts
                .entry(artifact.parent())
                .or_default()
                .push(artifact);
        }
        let mut active = Vec::new();
        for item in items {
            self.close_scopes(&mut active, item.parent(), &mut artifacts)?;
            match item {
                flow_domain::ModelItem::Data(d) => self.data(d)?,
                flow_domain::ModelItem::Node(node) => {
                    if node.kind() == NodeKind::SubProcess {
                        active.push(node.id());
                    }
                    let mut order = orders.remove(node.id()).unwrap_or_default();
                    order.sort_unstable();
                    self.node(node, (defaults.get(node.id()).copied(), &order), document)?;
                }
                flow_domain::ModelItem::Flow(flow) => {
                    self.flow(flow, document.documentation(flow.id()))?
                }
            }
        }
        self.close_scopes(&mut active, None, &mut artifacts)?;
        for item in artifacts.remove(&None).unwrap_or_default() {
            self.artifact(item)?;
        }
        if !artifacts.is_empty() {
            return Err(Failure::UnsupportedFormat);
        }
        Ok(())
    }

    fn close_scopes<'a>(
        &mut self,
        active: &mut Vec<&'a ElementId>,
        parent: Option<&ElementId>,
        artifacts: &mut BTreeMap<Option<&'a ElementId>, Vec<&flow_domain::Artifact>>,
    ) -> Written {
        while active.last().copied() != parent {
            let id = active.pop().ok_or(Failure::UnsupportedFormat)?;
            for item in artifacts.remove(&Some(id)).unwrap_or_default() {
                self.artifact(item)?;
            }
            self.push("    </bpmn:subProcess>\n")?;
        }
        Ok(())
    }

    fn data(&mut self, d: &flow_domain::DataItem) -> Written {
        use flow_domain::DataItem;
        let tag = match d {
            DataItem::Object {
                id: key,
                name,
                collection,
                ..
            } => {
                self.push("    <bpmn:dataObject")?;
                self.optional("id", Some(id(key)?))?;
                self.optional("name", name.as_deref())?;
                self.optional_bool("isCollection", *collection)?;
                "dataObject"
            }
            DataItem::Reference {
                id: key,
                name,
                target,
                ..
            } => {
                let (tag, attr, reference) = match target {
                    flow_domain::DataTarget::Object(key) => {
                        ("dataObjectReference", "dataObjectRef", Some(key))
                    }
                    flow_domain::DataTarget::Store(key) => {
                        ("dataStoreReference", "dataStoreRef", key.as_ref())
                    }
                };
                self.push(&format!("    <bpmn:{tag}"))?;
                self.optional("id", Some(id(key)?))?;
                self.optional("name", name.as_deref())?;
                self.optional(attr, reference.map(id).transpose()?)?;
                tag
            }
        };
        self.subject(d.subject())?;
        self.data_state(tag, "    ", d.state())
    }

    fn documentation(&mut self, notes: &[flow_domain::Documentation], indent: &str) -> Written {
        for note in notes {
            self.push(indent)?;
            self.push("<bpmn:documentation")?;
            self.optional("id", note.id.as_ref().map(id).transpose()?)?;
            self.optional("textFormat", note.explicit_plain.then_some("text/plain"))?;
            self.push(">")?;
            self.value(&note.text)?;
            self.push("</bpmn:documentation>\n")?;
        }
        Ok(())
    }

    fn roots(&mut self, items: &[flow_domain::RootDefinition]) -> Written {
        use flow_domain::RootDefinition;
        for item in items {
            let (tag, key, name) = match item {
                RootDefinition::Item {
                    id: key,
                    kind,
                    collection,
                } => {
                    use flow_domain::ItemKind;
                    self.push("  <bpmn:itemDefinition")?;
                    self.optional("id", Some(id(key)?))?;
                    self.optional(
                        "itemKind",
                        kind.map(|v| match v {
                            ItemKind::Information => "Information",
                            ItemKind::Physical => "Physical",
                        }),
                    )?;
                    self.optional_bool("isCollection", *collection)?;
                    self.push("/>\n")?;
                    continue;
                }
                RootDefinition::Category(category) => {
                    self.category(category)?;
                    continue;
                }
                RootDefinition::Error { id, name, .. } => ("error", id, name),
                RootDefinition::Escalation { id, name, .. } => ("escalation", id, name),
                RootDefinition::Signal { id, name } => ("signal", id, name),
                RootDefinition::Message { id, name } => ("message", id, name),
                RootDefinition::Store { id, name, .. } => ("dataStore", id, name),
                RootDefinition::GlobalTask { id, name } => ("globalTask", id, name),
                RootDefinition::GlobalUserTask { id, name } => ("globalUserTask", id, name),
            };
            self.push(&format!("  <bpmn:{tag}"))?;
            self.optional("id", Some(id(key)?))?;
            self.optional("name", name.as_deref())?;
            if let RootDefinition::Store { attributes, .. } = item {
                self.subject(attributes.subject.as_ref())?;
                self.optional("capacity", attributes.capacity())?;
                self.optional_bool("isUnlimited", attributes.unlimited)?;
                self.data_state(tag, "  ", attributes.state.as_ref())?;
                continue;
            }
            if let RootDefinition::Error { code, .. } = item {
                self.optional("errorCode", code.as_deref())?;
            }
            if let RootDefinition::Escalation { code, .. } = item {
                self.optional("escalationCode", code.as_deref())?;
            }
            self.push("/>\n")?;
        }
        Ok(())
    }
    fn category(&mut self, category: &flow_domain::Category) -> Written {
        self.push("  <bpmn:category")?;
        self.optional("id", Some(id(&category.id)?))?;
        self.optional("name", category.name.as_deref())?;
        self.push(">\n")?;
        for (key, value) in &category.values {
            self.push("    <bpmn:categoryValue")?;
            self.optional("id", Some(id(key)?))?;
            self.optional("value", value.as_deref())?;
            self.push("/>\n")?;
        }
        self.push("  </bpmn:category>\n")
    }
    fn artifact(&mut self, item: &flow_domain::Artifact) -> Written {
        use flow_domain::Artifact;
        match item {
            Artifact::Group { id: key, value, .. } => {
                self.push("    <bpmn:group")?;
                self.optional("id", Some(id(key)?))?;
                self.optional("categoryValueRef", value.as_ref().map(id).transpose()?)?;
                self.push("/>\n")
            }
            Artifact::Annotation {
                id: key,
                text,
                explicit_plain,
                ..
            } => {
                self.push("    <bpmn:textAnnotation")?;
                self.optional("id", Some(id(key)?))?;
                self.optional("textFormat", explicit_plain.then_some("text/plain"))?;
                if let Some(body) = text {
                    self.push("><bpmn:text>")?;
                    self.value(body)?;
                    self.push("</bpmn:text></bpmn:textAnnotation>\n")
                } else {
                    self.push("/>\n")
                }
            }
            Artifact::Association {
                id: key,
                source,
                target,
                explicit_none,
                ..
            } => {
                self.push("    <bpmn:association")?;
                self.optional("id", Some(id(key)?))?;
                self.optional("sourceRef", Some(id(source)?))?;
                self.optional("targetRef", Some(id(target)?))?;
                self.optional("associationDirection", explicit_none.then_some("None"))?;
                self.push("/>\n")
            }
        }
    }

    fn lanes(&mut self, document: &Process) -> Written {
        if document.lanes().is_empty() && !document.declares(Declaration::EmptyLaneSet) {
            return Ok(());
        }
        self.push("    <bpmn:laneSet")?;
        self.optional("id", document.lane_set_id().map(id).transpose()?)?;
        self.optional("name", document.lane_set_name())?;
        if document.lanes().is_empty() {
            return self.push("/>\n");
        }
        self.push(">\n")?;
        if let Some(parent) = document.lane_parent() {
            self.lane_start(&parent.lane)?;
            self.push("        <bpmn:childLaneSet")?;
            self.optional("id", parent.child_set.as_ref().map(id).transpose()?)?;
            self.optional("name", parent.child_name.as_deref())?;
            self.push(">\n")?;
        }
        for lane in document.declared_lanes() {
            self.lane_start(lane)?;
            for member in document.lane_refs(lane.id()) {
                let key = id(member)?;
                self.push(&format!(
                    "        <bpmn:flowNodeRef>{key}</bpmn:flowNodeRef>\n"
                ))?;
            }
            self.push("      </bpmn:lane>\n")?;
        }
        if document.lane_parent().is_some() {
            self.push("        </bpmn:childLaneSet>\n      </bpmn:lane>\n")?;
        }
        self.push("    </bpmn:laneSet>\n")
    }
    fn lane_start(&mut self, lane: &flow_domain::Lane) -> Written {
        self.push(&format!("      <bpmn:lane id=\"{}\"", id(lane.id())?))?;
        self.optional("name", (!lane.name().is_empty()).then_some(lane.name()))?;
        self.push(">\n")
    }

    fn optional_bool(&mut self, key: &str, value: Option<bool>) -> Written {
        self.optional(key, value.map(|v| if v { "true" } else { "false" }))
    }

    fn activity_attributes(&mut self, node: &FlowNode) -> Written {
        self.optional("calledElement", node.called_element().map(id).transpose()?)?;
        self.optional_bool("isInterrupting", node.start_interrupting())?;
        if let Some(a) = node.attachment() {
            self.optional("attachedToRef", Some(id(&a.activity)?))?;
            self.optional_bool("cancelActivity", a.cancel)?;
            self.optional_bool("parallelMultiple", a.parallel)?;
        }
        if node.kind().is_task() {
            self.optional("messageRef", node.message_ref().map(id).transpose()?)?;
            self.optional("implementation", node.implementation())?;
            self.optional("scriptFormat", node.script_format())?;
            self.optional("instantiate", node.explicit_non_start().then_some("false"))?;
        }
        use flow_domain::SubprocessTrigger;
        match node.trigger() {
            SubprocessTrigger::Implicit => {}
            SubprocessTrigger::Normal => self.optional("triggeredByEvent", Some("false"))?,
            SubprocessTrigger::Event => self.optional("triggeredByEvent", Some("true"))?,
            SubprocessTrigger::Invalid => return Err(Failure::ReviewOnly),
        }
        for ((name, value), explicit) in crate::xml_boundary::ACTIVITY_DEFAULTS
            .into_iter()
            .zip(node.activity_defaults())
        {
            self.optional(name, explicit.then_some(value))?;
        }
        Ok(())
    }

    fn node(
        &mut self,
        node: &FlowNode,
        (default, order): (Option<&str>, &[(core::num::NonZeroUsize, &str)]),
        document: &Process,
    ) -> Written {
        let tag = node_tag(node.kind());
        if node.parent().is_some() {
            self.push("  ")?;
        }
        self.push(&format!("    <bpmn:{tag} id=\"{}\"", id(node.id())?))?;
        self.optional("name", node.name())?;
        if node.internal_pool() {
            self.optional("processRef", node.process_scope().map(id).transpose()?)?;
        }
        self.optional("default", default)?;
        self.activity_attributes(node)?;
        self.optional(
            "gatewayDirection",
            node.direction().map(crate::xml_boundary::direction_name),
        )?;

        let notes = document.documentation(node.id());
        let inputs = document.incoming_refs(node.id());
        let outputs = document.outgoing_refs(node.id());
        let definition = event_definition(node.kind());
        if node.kind() != NodeKind::SubProcess
            && node.activity_loop().is_none()
            && node.script_body().is_none()
            && !document.has_task_data(node.id())
            && definition.is_none()
            && notes.is_empty()
            && order.is_empty()
            && inputs.is_empty()
            && outputs.is_empty()
        {
            return self.push("/>\n");
        }
        self.push(">\n")?;
        self.documentation(notes, "      ")?;
        self.flow_refs(inputs, outputs, order)?;
        self.task_data(document, node.id())?;
        self.activity_body(node)?;
        if let Some(name) = definition {
            self.push(&format!("      <bpmn:{name}"))?;
            self.optional("id", node.event_id().map(id).transpose()?)?;
            self.optional("name", node.link_name())?;
            self.optional("messageRef", node.message_ref().map(id).transpose()?)?;
            self.optional("errorRef", node.error_ref().map(id).transpose()?)?;
            self.optional("signalRef", node.signal_ref().map(id).transpose()?)?;
            self.optional("escalationRef", node.escalation_ref().map(id).transpose()?)?;
            self.event_body(name, node.event_expression())?;
        }
        if node.kind() == NodeKind::SubProcess {
            return Ok(());
        }
        self.push(&format!("    </bpmn:{tag}>\n"))
    }

    fn flow_refs(
        &mut self,
        inputs: &[ElementId],
        outputs: &[ElementId],
        order: &[(core::num::NonZeroUsize, &str)],
    ) -> Written {
        for (name, routes) in [("incoming", inputs), ("outgoing", outputs)] {
            for reference in routes {
                self.push(&format!(
                    "      <bpmn:{name}>{}</bpmn:{name}>\n",
                    id(reference)?
                ))?;
            }
        }
        for (_, route) in order {
            self.push(&format!("      <bpmn:outgoing>{route}</bpmn:outgoing>\n"))?;
        }
        Ok(())
    }

    fn task_data(&mut self, p: &Process, task: &ElementId) -> Written {
        if let Some(spec) = p.task_io(task) {
            self.task_io(spec)?;
        }
        for property in p.task_properties(task) {
            self.push("      <bpmn:property")?;
            self.optional("id", Some(id(&property.id)?))?;
            self.optional("name", property.name.as_deref())?;
            self.subject(property.subject.as_ref())?;
            self.data_state("property", "      ", property.state.as_ref())?;
        }
        // tActivity は全入力のあとに出力を並べる。外部の宣言順を暗黙に変えない。
        let mut output_seen = false;
        for link in p.task_links(task) {
            if output_seen && link.input {
                return Err(Failure::UnsupportedFormat);
            }
            output_seen |= !link.input;
            let (tag, source, target) = if link.input {
                (
                    "dataInputAssociation",
                    Some(&link.data),
                    link.slot.as_ref().ok_or(Failure::UnsupportedFormat)?,
                )
            } else {
                ("dataOutputAssociation", link.slot.as_ref(), &link.data)
            };
            self.push(&format!("      <bpmn:{tag} id=\"{}\">\n", id(&link.id)?))?;
            if let Some(key) = source {
                self.push(&format!(
                    "        <bpmn:sourceRef>{}</bpmn:sourceRef>\n",
                    id(key)?
                ))?;
            }
            self.push(&format!(
                "        <bpmn:targetRef>{}</bpmn:targetRef>\n      </bpmn:{tag}>\n",
                id(target)?
            ))?;
        }
        Ok(())
    }

    fn subject(&mut self, key: Option<&ElementId>) -> Written {
        self.optional("itemSubjectRef", key.map(id).transpose()?)
    }
    fn data_state(
        &mut self,
        tag: &str,
        indent: &str,
        state: Option<&flow_domain::DataState>,
    ) -> Written {
        let Some(state) = state else {
            return self.push("/>\n");
        };
        self.push(&format!(">\n{indent}  <bpmn:dataState"))?;
        self.optional("id", state.id.as_ref().map(id).transpose()?)?;
        self.optional("name", state.name.as_deref())?;
        self.push(&format!("/>\n{indent}</bpmn:{tag}>\n"))
    }
    fn task_io(&mut self, spec: &flow_domain::IoSpecification) -> Written {
        self.push("      <bpmn:ioSpecification")?;
        self.optional("id", spec.id().map(id).transpose()?)?;
        self.push(">\n")?;
        for (tag, items) in [("dataInput", spec.inputs()), ("dataOutput", spec.outputs())] {
            for item in items {
                self.push(&format!("        <bpmn:{tag}"))?;
                self.optional("id", Some(id(&item.id)?))?;
                self.optional("name", item.name.as_deref())?;
                self.subject(item.subject.as_ref())?;
                self.optional_bool("isCollection", item.collection)?;
                self.data_state(tag, "        ", item.state.as_ref())?;
            }
        }
        for (tag, input, sets) in [
            ("inputSet", true, spec.input_sets()),
            ("outputSet", false, spec.output_sets()),
        ] {
            for set in sets {
                self.push(&format!("        <bpmn:{tag}"))?;
                self.optional("id", set.id.as_ref().map(id).transpose()?)?;
                self.optional("name", set.name.as_deref())?;
                self.push(">\n")?;
                for (entry, kind) in crate::xml_boundary::IoReference::elements(input) {
                    for key in kind.keys(set) {
                        self.push(&format!(
                            "          <bpmn:{entry}>{}</bpmn:{entry}>\n",
                            id(key)?
                        ))?;
                    }
                }
                self.push(&format!("        </bpmn:{tag}>\n"))?;
            }
        }
        self.push("      </bpmn:ioSpecification>\n")
    }

    fn activity_body(&mut self, node: &FlowNode) -> Written {
        if let Some(value) = node.activity_loop() {
            self.activity_loop(value)?;
        }
        if let Some(body) = node.script_body() {
            self.push("      <bpmn:script>")?;
            self.value(body)?;
            self.push("</bpmn:script>\n")?;
        }
        Ok(())
    }

    fn activity_loop(&mut self, value: &flow_domain::ActivityLoop) -> Written {
        use flow_domain::LoopKind;
        let (tag, key, flag) = match value.kind {
            LoopKind::Standard { test_before } => (
                crate::xml_boundary::STANDARD_LOOP,
                "testBefore",
                test_before,
            ),
            LoopKind::MultiInstance { sequential } => {
                (crate::xml_boundary::MULTI_LOOP, "isSequential", sequential)
            }
        };
        self.push(&format!("      <bpmn:{tag}"))?;
        self.optional("id", value.id.as_ref().map(id).transpose()?)?;
        self.optional_bool(key, flag)?;
        self.push("/>\n")
    }

    fn event_body(
        &mut self,
        definition: &str,
        expr: Option<&flow_domain::EventExpression>,
    ) -> Written {
        use flow_domain::EventExpressionKind;
        let Some(expr) = expr else {
            return self.push("/>\n");
        };
        let tag = match expr.kind {
            EventExpressionKind::Condition => crate::xml_boundary::EVENT_CONDITION,
            EventExpressionKind::Date => crate::xml_boundary::DATE,
            EventExpressionKind::Duration => crate::xml_boundary::DURATION,
            EventExpressionKind::Cycle => crate::xml_boundary::CYCLE,
        };
        self.push(&format!(">\n        <bpmn:{tag}"))?;
        self.optional("id", expr.id.as_ref().map(id).transpose()?)?;
        self.optional("xsi:type", expr.formal.then_some("bpmn:tFormalExpression"))?;
        self.optional("language", expr.language.as_deref())?;
        self.push(">")?;
        self.value(&expr.text)?;
        self.push(&format!("</bpmn:{tag}>\n      </bpmn:{definition}>\n"))
    }

    fn flow(&mut self, flow: &SequenceFlow, notes: &[flow_domain::Documentation]) -> Written {
        if flow.parent().is_some() {
            self.push("  ")?;
        }
        self.push(&format!(
            "    <bpmn:sequenceFlow id=\"{}\" sourceRef=\"{}\" targetRef=\"{}\"",
            id(flow.id())?,
            id(flow.source())?,
            id(flow.target())?
        ))?;
        self.optional("name", flow.name())?;
        self.optional_bool("isImmediate", flow.immediate())?;
        if notes.is_empty() && flow.condition() == Condition::Absent {
            return self.push("/>\n");
        }
        self.push(">\n")?;
        self.documentation(notes, "      ")?;
        match flow.condition() {
            Condition::Absent => {}
            Condition::Expression(text) => {
                self.push("      <bpmn:conditionExpression xsi:type=\"bpmn:tFormalExpression\"")?;
                self.optional("id", flow.condition_id().map(id).transpose()?)?;
                self.optional("language", flow.language())?;
                self.push(">")?;
                self.value(text)?;
                self.push("</bpmn:conditionExpression>\n")?;
            }
        }
        self.push("    </bpmn:sequenceFlow>\n")
    }

    fn collaboration_id(p: &Process) -> Result<&str, Failure> {
        if let Some(scope) = p.collaboration_scope() {
            return id(scope.id());
        }
        p.participant()
            .map_or(Ok("FlowDI_Collaboration"), |local| id(&local.collaboration))
    }
    fn collaboration(&mut self, p: &Process, process: Option<&str>) -> Written {
        self.push(&format!(
            "  <bpmn:collaboration id=\"{}\">\n",
            Self::collaboration_id(p)?
        ))?;
        if let Some(process) = process {
            let local = p.participant();
            let key = local.map_or(Ok("FlowDI_Local"), |l| id(&l.id))?;
            self.push(&format!(
                "    <bpmn:participant id=\"{key}\" processRef=\"{process}\""
            ))?;
            self.optional("name", local.and_then(|l| l.name.as_deref()))?;
            self.push("/>\n")?;
        }
        for pool in p.pools() {
            self.node(pool, (None, &[]), p)?;
        }
        for f in p.flows().iter().filter(|f| f.is_message()) {
            self.push(&format!(
                "    <bpmn:messageFlow id=\"{}\" sourceRef=\"{}\" targetRef=\"{}\"",
                id(f.id())?,
                id(f.source())?,
                id(f.target())?
            ))?;
            self.optional("name", f.name())?;
            self.optional("messageRef", f.message_ref().map(id).transpose()?)?;
            self.push("/>\n")?;
        }
        self.push("  </bpmn:collaboration>\n")
    }

    fn styles(&mut self, p: &Process) -> Written {
        for style in p.styles() {
            self.push(&format!(
                "    <bpmndi:BPMNLabelStyle id=\"{}\">\n      <dc:Font",
                id(style.id())?
            ))?;
            self.optional("name", style.name())?;
            self.optional("size", style.size())?;
            for (key, flag) in crate::xml_boundary::FLAGS.into_iter().zip(style.flags()) {
                self.optional(key, flag.map(|v| if v { "true" } else { "false" }))?;
            }
            self.push("/>\n    </bpmndi:BPMNLabelStyle>\n")?;
        }
        Ok(())
    }

    fn label(&mut self, label: Option<&flow_domain::Label>) -> Written {
        let Some(label) = label else { return Ok(()) };
        self.push("        <bpmndi:BPMNLabel")?;
        self.optional("id", label.id.as_ref().map(id).transpose()?)?;
        self.optional("labelStyle", label.style.as_ref().map(id).transpose()?)?;
        if let Some(position) = &label.position {
            let [x, y, w, h] = position.dimensions();
            self.push(&format!(">\n          <dc:Bounds x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\"/>\n        </bpmndi:BPMNLabel>\n"))?;
        } else {
            self.push("/>\n")?;
        }
        Ok(())
    }
    fn diagram(&mut self, document: &Process, process: &str, index: usize) -> Written {
        let suffix = if index == 0 {
            String::new()
        } else {
            format!("_{index}")
        };
        self.push(&format!(
            "  <bpmndi:BPMNDiagram id=\"FlowDI_Diagram{suffix}\""
        ))?;
        if let Some(info) = document.diagram_info() {
            self.optional("name", info.name())?;
            self.optional("documentation", info.documentation())?;
            self.optional("resolution", info.resolution())?;
        }
        self.push(">\n")?;
        self.push(&format!(
            "    <bpmndi:BPMNPlane id=\"FlowDI_Plane{suffix}\" bpmnElement=\"{process}\">\n"
        ))?;
        if let Some(local) = document.participant() {
            self.shape(
                &local.id,
                Some(&local.bounds),
                (local.label.as_ref(), horizontal(local.horizontal)),
            )?;
        } else if let Some(b) = document.local_pool() {
            self.push(&format!("      <bpmndi:BPMNShape id=\"FlowDI_S_FlowDI_Local\" bpmnElement=\"FlowDI_Local\" isHorizontal=\"true\">\n        <dc:Bounds x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/>\n      </bpmndi:BPMNShape>\n",b.origin().x(),b.origin().y(),b.width(),b.height()))?;
        }
        self.plane_items(document, false)?;
        self.styles(document)?;
        self.push("  </bpmndi:BPMNDiagram>\n")?;
        if let Some(owner) = document.subplane() {
            self.push("  <bpmndi:BPMNDiagram id=\"FlowDI_SubDiagram\">\n")?;
            self.push(&format!(
                "    <bpmndi:BPMNPlane id=\"FlowDI_SubPlane\" bpmnElement=\"{}\">\n",
                id(owner)?
            ))?;
            self.plane_items(document, true)?;
            self.push("  </bpmndi:BPMNDiagram>\n")?;
        }
        Ok(())
    }
    fn plane_items(&mut self, document: &Process, child: bool) -> Written {
        use flow_domain::PlaneItem;
        for item in document.plane() {
            if document
                .subplane()
                .is_some_and(|owner| item.on_subplane(owner))
                != child
            {
                continue;
            }
            match item {
                PlaneItem::Lane(l) => self.shape(
                    l.id(),
                    Some(l.bounds()),
                    (
                        l.label(),
                        horizontal(l.explicit_horizontal().then_some(true)),
                    ),
                )?,
                PlaneItem::Node(n) => {
                    self.shape(n.id(), n.bounds(), (n.label(), Self::shape_options(n)))?
                }
                PlaneItem::Edge(flow) => self.edge(flow)?,
                PlaneItem::DataLink(link) => {
                    let (a, b) = if link.input {
                        (&link.data, &link.task)
                    } else {
                        (&link.task, &link.data)
                    };
                    let refs = (
                        link.shape_refs.0.then_some(a),
                        link.shape_refs.1.then_some(b),
                    );
                    self.edge_di(&link.id, &link.layout, (refs, None))?;
                }
                PlaneItem::Data(d) => self.shape(d.id(), d.bounds(), (d.label(), ""))?,
                PlaneItem::Artifact(item) => self.artifact_di(item)?,
            }
        }
        self.push("    </bpmndi:BPMNPlane>\n")
    }

    fn shape_options(n: &FlowNode) -> &'static str {
        if n.kind().process_container() {
            if n.omitted_expansion() {
                ""
            } else if n.collapsed() {
                " isExpanded=\"false\""
            } else {
                " isExpanded=\"true\""
            }
        } else if n.internal_pool() {
            horizontal(n.pool_horizontal())
        } else if n.kind() == NodeKind::Pool {
            horizontal(Some(true))
        } else {
            match n.explicit_marker() {
                Some(true) => " isMarkerVisible=\"true\"",
                Some(false) => " isMarkerVisible=\"false\"",
                None => "",
            }
        }
    }

    fn shape(
        &mut self,
        element: &ElementId,
        bounds: Option<&flow_domain::Bounds>,
        (label, orientation): (Option<&flow_domain::Label>, &str),
    ) -> Written {
        let key = id(element)?;
        let b = bounds.ok_or(Failure::MissingDiagram)?;
        self.push(&format!(
            "      <bpmndi:BPMNShape id=\"{}\" bpmnElement=\"{key}\"{orientation}>\n",
            shape_id(element)?
        ))?;
        self.push(&format!(
            "        <dc:Bounds x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/>\n",
            b.origin().x(),
            b.origin().y(),
            b.width(),
            b.height()
        ))?;
        self.label(label)?;
        self.push("      </bpmndi:BPMNShape>\n")?;
        Ok(())
    }
    fn artifact_di(&mut self, item: &flow_domain::Artifact) -> Written {
        use flow_domain::Artifact;
        match item {
            Artifact::Group {
                id, bounds, label, ..
            } => self.shape(id, Some(bounds), (label.as_ref(), "")),
            Artifact::Annotation { id, bounds, .. } => self.shape(id, Some(bounds), (None, "")),
            Artifact::Association {
                id,
                source,
                target,
                shape_refs,
                layout,
                ..
            } => self.edge_di(
                id,
                layout,
                (
                    (
                        shape_refs.0.then_some(source),
                        shape_refs.1.then_some(target),
                    ),
                    None,
                ),
            ),
        }
    }
    fn edge(&mut self, flow: &SequenceFlow) -> Written {
        let edge = flow.layout().ok_or(Failure::MissingDiagram)?;
        self.edge_di(flow.id(), edge, (flow.shape_refs(), flow.label()))
    }
    fn edge_di(
        &mut self,
        element: &ElementId,
        edge: &flow_domain::EdgeLayout,
        (refs, label): (ShapeRefs<'_>, Option<&flow_domain::Label>),
    ) -> Written {
        let key = id(element)?;
        self.push(&format!(
            "      <bpmndi:BPMNEdge id=\"FlowDI_E_{key}\" bpmnElement=\"{key}\""
        ))?;
        let (source, target) = refs;
        self.optional(
            "sourceElement",
            source.map(shape_id).transpose()?.as_deref(),
        )?;
        self.optional(
            "targetElement",
            target.map(shape_id).transpose()?.as_deref(),
        )?;
        self.push(">\n")?;
        for point in edge.points() {
            self.push(&format!(
                "        <di:waypoint x=\"{}\" y=\"{}\"/>\n",
                point.x(),
                point.y()
            ))?;
        }
        self.label(label)?;
        self.push("      </bpmndi:BPMNEdge>\n")?;
        Ok(())
    }
}
