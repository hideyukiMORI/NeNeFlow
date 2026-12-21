use super::{MODEL, StartTag, XmlFailure, XmlRejection};
use alloc::{collections::BTreeMap, string::String, vec::Vec};
use flow_domain::{DiagramRejection, ElementId, Process};
use xml::common::TextPosition;

pub(super) struct Links {
    owner: Option<ElementId>,
    depth: usize,
    text: Option<(bool, String)>,
    incoming: BTreeMap<ElementId, Vec<ElementId>>,
    outgoing: BTreeMap<ElementId, Vec<ElementId>>,
    position: Option<TextPosition>,
}

impl Links {
    pub(super) fn new() -> Self {
        Self {
            owner: None,
            depth: 0,
            text: None,
            incoming: BTreeMap::new(),
            outgoing: BTreeMap::new(),
            position: None,
        }
    }
    pub(super) fn enter(&mut self, id: &ElementId, depth: usize) {
        self.depth = depth;
        self.owner = Some(id.clone());
    }

    pub(super) fn start(
        &mut self,
        tag: &StartTag<'_>,
        conditional_gateway: bool,
    ) -> Result<bool, XmlRejection> {
        if self.text.is_some() {
            return Err(XmlRejection::InvalidOutgoing);
        }
        if self.owner.is_none()
            || tag.depth != self.depth + 1
            || tag.name.namespace.as_deref() != Some(MODEL)
        {
            return Ok(false);
        }
        let incoming = match tag.name.local_name.as_str() {
            "incoming" => true,
            "outgoing" if !conditional_gateway => false,
            _ => return Ok(false),
        };
        self.text = Some((incoming, String::new()));
        self.position = Some(tag.position);
        Ok(true)
    }

    pub(super) fn append(&mut self, value: &str) {
        if let Some((_, text)) = &mut self.text {
            text.push_str(value);
        }
    }

    pub(super) fn close(&mut self, depth: usize) -> Result<(), XmlRejection> {
        if depth == self.depth {
            self.owner = None;
        }
        if depth == self.depth + 1
            && let Some((incoming, text)) = self.text.take()
        {
            let owner = self.owner.as_ref().ok_or(XmlRejection::OutsideProcess)?;
            let (map, reason) = if incoming {
                (&mut self.incoming, XmlRejection::InvalidTarget)
            } else {
                (&mut self.outgoing, XmlRejection::InvalidSource)
            };
            let id = ElementId::parse(text.trim()).map_err(|_| reason)?;
            map.entry(owner.clone()).or_default().push(id);
        }
        Ok(())
    }

    pub(super) fn attach(self, process: Process) -> Result<Process, XmlFailure> {
        let Some(position) = self.position else {
            return Ok(process);
        };
        process
            .with_flow_refs(self.incoming, self.outgoing)
            .map_err(|error| {
                let reason = if error == DiagramRejection::InvalidTarget {
                    XmlRejection::InvalidTarget
                } else {
                    XmlRejection::InvalidSource
                };
                XmlFailure::at(reason, position)
            })
    }
}
