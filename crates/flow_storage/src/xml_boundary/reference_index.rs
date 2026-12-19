mod connection;
mod element;

use super::{MODEL, StartTag, XmlFailure, XmlRejection};
use alloc::{collections::BTreeMap, string::String, vec::Vec};
use connection::Connection;
use element::Element;
use xml::{attribute::OwnedAttribute, common::TextPosition};

pub(super) struct ReferenceIndex {
    ids: BTreeMap<String, Element>,
    pending: Vec<Connection>,
    process: Option<usize>,
    seen: bool,
}

impl ReferenceIndex {
    pub(super) fn new() -> Self {
        Self {
            ids: BTreeMap::new(),
            pending: Vec::new(),
            process: None,
            seen: false,
        }
    }

    pub(super) fn record(&mut self, tag: StartTag<'_>) -> Result<(), XmlRejection> {
        let StartTag {
            name,
            attrs,
            position,
            depth,
        } = tag;
        if name.namespace.as_deref() != Some(MODEL) {
            return Ok(());
        }
        if name.local_name == "process" {
            if self.seen || depth != 2 {
                return Err(XmlRejection::ProcessCount);
            }
            self.seen = true;
            self.process = Some(depth);
        }
        let kind = Element::named(&name.local_name);
        let id = attribute(attrs, "id");
        if !matches!(kind, Element::Other) {
            if self.process != Some(depth - 1) {
                return Err(XmlRejection::OutsideProcess);
            }
            id.ok_or(XmlRejection::InvalidId)?;
        }
        if let Some(value) = id {
            if value.is_empty() || value.contains(char::is_whitespace) {
                return Err(XmlRejection::InvalidId);
            }
            if self.ids.insert(value.into(), kind).is_some() {
                return Err(XmlRejection::DuplicateId);
            }
        }
        if matches!(kind, Element::Flow) {
            self.pending.push(Connection::read(attrs, position)?);
        }
        Ok(())
    }

    pub(super) fn close(&mut self, depth: usize) {
        if self.process == Some(depth) {
            self.process = None;
        }
    }

    pub(super) fn finish(self, position: TextPosition) -> Result<(), XmlFailure> {
        if !self.seen {
            return Err(XmlFailure::at(XmlRejection::ProcessCount, position));
        }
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
        }
        Ok(())
    }
}

fn attribute<'a>(attrs: &'a [OwnedAttribute], local: &str) -> Option<&'a str> {
    attrs
        .iter()
        .find(|a| a.name.namespace.is_none() && a.name.local_name == local)
        .map(|a| a.value.as_str())
}
