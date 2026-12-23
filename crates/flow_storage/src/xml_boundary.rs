use crate::{InputPair, PairFailure, ParsedPair, XmlFailure, XmlRejection};
use flow_domain::Process;
use xml::attribute::OwnedAttribute;
mod io_reference;
mod qualified;
pub(crate) use io_reference::IoReference;
pub(crate) use qualified::Qualified;
mod reference_index;
pub(crate) use reference_index::FLAGS;
mod start_tag;
use reference_index::Pages;
use start_tag::StartTag;
use xml::common::{Position, TextPosition};
use xml::name::OwnedName;
use xml::namespace::Namespace;
use xml::reader::{ParserConfig, XmlEvent};

pub(crate) const STANDARD_LOOP: &str = "standardLoopCharacteristics";
pub(crate) const MULTI_LOOP: &str = "multiInstanceLoopCharacteristics";
pub(crate) const CATCH: &str = "intermediateCatchEvent";
pub(crate) const THROW: &str = "intermediateThrowEvent";
pub(crate) const CONDITIONAL_EVENT: &str = "conditionalEventDefinition";
pub(crate) const EVENT_CONDITION: &str = "condition";
pub(crate) const LINK_EVENT: &str = "linkEventDefinition";
pub(crate) const TIMER_EVENT: &str = "timerEventDefinition";
pub(crate) const DATE: &str = "timeDate";
pub(crate) const CYCLE: &str = "timeCycle";
pub(crate) const DURATION: &str = "timeDuration";
pub(crate) const TERMINATE_EVENT: &str = "terminateEventDefinition";
pub(crate) const BOUNDARY: &str = "boundaryEvent";
pub(crate) const ERROR_EVENT: &str = "errorEventDefinition";
pub(crate) const SIGNAL_EVENT: &str = "signalEventDefinition";
pub(crate) const ESCALATION_EVENT: &str = "escalationEventDefinition";
pub(crate) const MESSAGE_EVENT: &str = "messageEventDefinition";
pub(crate) const START: &str = "startEvent";
pub(crate) const END: &str = "endEvent";
pub(crate) const TASK: &str = "task";
pub(crate) const USER_TASK: &str = "userTask";
pub(crate) const SERVICE_TASK: &str = "serviceTask";
pub(crate) const SEND_TASK: &str = "sendTask";
pub(crate) const RECEIVE_TASK: &str = "receiveTask";
pub(crate) const MANUAL_TASK: &str = "manualTask";
pub(crate) const BUSINESS_RULE_TASK: &str = "businessRuleTask";
pub(crate) const SCRIPT_TASK: &str = "scriptTask";
pub(crate) const INCLUSIVE: &str = "inclusiveGateway";
pub(crate) const GATEWAY: &str = "exclusiveGateway";
pub(crate) const EVENT_GATEWAY: &str = "eventBasedGateway";
pub(crate) const PARALLEL: &str = "parallelGateway";
pub(crate) const SUB_PROCESS: &str = "subProcess";
pub(crate) const BPMNDI: &str = "http://www.omg.org/spec/BPMN/20100524/DI";
pub(crate) const DI: &str = "http://www.omg.org/spec/DD/20100524/DI";
pub(crate) const DC: &str = "http://www.omg.org/spec/DD/20100524/DC";
pub(crate) const MODEL: &str = "http://www.omg.org/spec/BPMN/20100524/MODEL";
pub(crate) const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";
pub(crate) const SCHEMA: &str = "http://www.omg.org/spec/BPMN/20100524/MODEL http://www.omg.org/spec/BPMN/2.0/20100501/BPMN20.xsd";
pub(crate) const RELATIVE_SCHEMA: &str = "http://www.omg.org/spec/BPMN/20100524/MODEL BPMN20.xsd";
pub(crate) const TYPE_LANGUAGE: &str = "http://www.w3.org/2001/XMLSchema";
pub(crate) const ACTIVITY_DEFAULTS: [(&str, &str); 3] = [
    ("startQuantity", "1"),
    ("completionQuantity", "1"),
    ("isForCompensation", "false"),
];
pub(crate) fn direction_name(value: flow_domain::GatewayDirection) -> &'static str {
    use flow_domain::GatewayDirection as Direction;
    match value {
        Direction::Unspecified => "Unspecified",
        Direction::Diverging => "Diverging",
        Direction::Converging => "Converging",
        Direction::Mixed => "Mixed",
    }
}
pub(crate) const MODELER: &str = "http://camunda.org/schema/modeler/1.0";
pub(crate) const BPSIM: &str = "http://www.bpsim.org/schemas/1.0";
pub(crate) const VALUE: usize = 1024 * 1024;

impl InputPair {
    /// 構文と順序フローの参照を確認する。協調図と独立したプロセス図を区別する。
    pub fn parse_bpmn(
        &self,
        request: &flow_review::ReviewRequest,
    ) -> Result<ParsedPair, PairFailure> {
        Ok(ParsedPair::from_processes(
            parse(&|| request.is_cancelled(), self.old_bytes()).map_err(PairFailure::Old)?,
            parse(&|| request.is_cancelled(), self.new_bytes()).map_err(PairFailure::New)?,
        ))
    }
}

struct XmlBoundary {
    depth: usize,
    elements: usize,
    text_size: usize,
    references: Pages,
    qualified: Qualified,
    qname: Option<(Namespace, alloc::string::String)>,
}

pub(crate) fn reader(bytes: &[u8]) -> xml::reader::EventReader<&[u8]> {
    ParserConfig::new()
        .allow_multiple_root_elements(false)
        .max_entity_expansion_length(0)
        .max_entity_expansion_depth(0)
        .max_attributes(256)
        .max_name_length(4096)
        .max_data_length(VALUE)
        .max_attribute_length(VALUE)
        .coalesce_characters(false)
        .ignore_comments(false)
        .create_reader(bytes)
}

pub(crate) fn parse(cancelled: &dyn Fn() -> bool, bytes: &[u8]) -> Result<Process, XmlFailure> {
    let mut reader = reader(bytes);
    let mut state = XmlBoundary::new();
    loop {
        if cancelled() {
            return Err(XmlFailure::at(XmlRejection::Cancelled, reader.position()));
        }
        let event = reader
            .next()
            .map_err(|error| XmlFailure::at(XmlRejection::Syntax, error.position()))?;
        if event == XmlEvent::EndDocument {
            return state.references.finish(cancelled, reader.position());
        }
        if state.depth == 1 {
            state
                .references
                .select(&event, bytes, cancelled)
                .map_err(|reason| XmlFailure::at(reason, reader.position()))?;
        }
        state
            .accept(event, reader.position())
            .map_err(|reason| XmlFailure::at(reason, reader.position()))?;
    }
}

impl XmlBoundary {
    fn new() -> Self {
        Self {
            depth: 0,
            elements: 0,
            text_size: 0,
            references: Pages::new(),
            qualified: Qualified::new(),
            qname: None,
        }
    }
    fn accept(&mut self, event: XmlEvent, position: TextPosition) -> Result<(), XmlRejection> {
        match event {
            XmlEvent::Doctype { .. } => Err(XmlRejection::Doctype),
            XmlEvent::StartElement {
                name,
                mut attributes,
                namespace,
            } => {
                self.start(&name, &attributes, &namespace)?;
                if self.qname.is_some() {
                    return Err(XmlRejection::InvalidOutgoing);
                }
                self.qualified
                    .attributes(&name, &namespace, &mut attributes);
                let bpsim = self.depth == 1 && namespace.get("bpsim") == Some(BPSIM);
                if name.namespace.as_deref() == Some(MODEL)
                    && matches!(name.local_name.as_str(), "incoming" | "outgoing")
                {
                    self.qname = Some((namespace, alloc::string::String::new()));
                }
                self.references.active().record(StartTag {
                    bpsim,
                    name: &name,
                    attrs: &attributes,
                    position,
                    depth: self.depth,
                })
            }
            XmlEvent::EndElement { .. } => {
                if let Some((ns, mut value)) = self.qname.take() {
                    self.qualified.resolve(&ns, &mut value);
                    self.references.active().text(&value);
                }
                self.references.active().close(self.depth)?;
                self.depth -= 1;
                self.text_size = 0;
                Ok(())
            }
            XmlEvent::Characters(text) | XmlEvent::CData(text) | XmlEvent::Whitespace(text) => {
                self.text_size += text.len();
                check_value(self.text_size)?;
                if let Some((_, value)) = &mut self.qname {
                    value.push_str(&text);
                } else {
                    self.references.active().text(&text);
                }
                Ok(())
            }
            XmlEvent::Comment(text) => check_value(text.len()),
            XmlEvent::ProcessingInstruction { data, .. } => {
                check_value(data.map_or(0, |text| text.len()))
            }
            XmlEvent::StartDocument { .. } | XmlEvent::EndDocument => Ok(()),
        }
    }

    fn start(
        &mut self,
        name: &OwnedName,
        attributes: &[OwnedAttribute],
        namespace: &Namespace,
    ) -> Result<(), XmlRejection> {
        self.depth += 1;
        self.elements += 1;
        self.text_size = 0;
        if self.depth == 1
            && (name.local_name != "definitions" || name.namespace.as_deref() != Some(MODEL))
        {
            return Err(XmlRejection::WrongRoot);
        }
        if self.depth > 128 {
            return Err(XmlRejection::Depth);
        }
        if self.elements > 100_000 {
            return Err(XmlRejection::Elements);
        }
        if namespace
            .iter()
            .map(|(key, value)| key.len() + value.len())
            .sum::<usize>()
            > 65536
        {
            return Err(XmlRejection::Namespaces);
        }
        check_attributes(attributes)
    }
}

fn check_value(size: usize) -> Result<(), XmlRejection> {
    if size > VALUE {
        return Err(XmlRejection::Value);
    }
    Ok(())
}

fn check_attributes(attributes: &[OwnedAttribute]) -> Result<(), XmlRejection> {
    for (index, attribute) in attributes.iter().enumerate() {
        check_value(attribute.value.len())?;
        if attributes[..index].iter().any(|other| {
            other.name.namespace == attribute.name.namespace
                && other.name.local_name == attribute.name.local_name
        }) {
            return Err(XmlRejection::DuplicateAttribute);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
