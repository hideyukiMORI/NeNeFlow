mod connection;
mod gateway;
use flow_domain::{ElementId, Process};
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
    pending: Vec<Connection>,
    process: Option<usize>,
    seen: bool,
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
            pending: Vec::new(),
            process: None,
            seen: false,
            gateways: BTreeMap::new(),
            open_gateway: None,
        }
    }

    pub(super) fn record(&mut self, tag: StartTag<'_>) -> Result<(), XmlRejection> {
        if self.condition_depth.is_some() {
            return Err(XmlRejection::NestedCondition);
        }
        if let Some(gateway) = self.active_gateway() {
            gateway.start(&tag)?;
        }
        if tag.name.namespace.as_deref() != Some(MODEL) {
            return Ok(());
        }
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
            if local == "exclusiveGateway" {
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

    pub(super) fn finish(mut self, position: TextPosition) -> Result<Process, XmlFailure> {
        if !self.seen {
            return Err(XmlFailure::at(XmlRejection::ProcessCount, position));
        }
        let mut flows = Vec::with_capacity(self.pending.len());
        for flow in self.pending {
            if !matches!(
                self.ids.get(&flow.source),
                Some(Element::Start | Element::Step)
            ) {
                return Err(XmlFailure::at(XmlRejection::InvalidSource, flow.position));
            }
            if !matches!(
                self.ids.get(&flow.target),
                Some(Element::End | Element::Step)
            ) {
                return Err(XmlFailure::at(XmlRejection::InvalidTarget, flow.position));
            }
            let gateway = self.gateways.get_mut(&flow.source);
            flows.push(flow.into_flow(gateway)?);
        }
        for gateway in self.gateways.into_values() {
            gateway.finish()?;
        }
        Ok(Process::new(self.process_id, self.default_language, flows))
    }
}

fn attribute<'a>(attrs: &'a [OwnedAttribute], local: &str) -> Option<&'a str> {
    attrs
        .iter()
        .find(|a| a.name.namespace.is_none() && a.name.local_name == local)
        .map(|a| a.value.as_str())
}
