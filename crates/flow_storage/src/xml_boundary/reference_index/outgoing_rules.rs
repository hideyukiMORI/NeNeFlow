use super::{XmlFailure, XmlRejection, attribute};
use alloc::{collections::BTreeMap, string::String};
use core::num::NonZeroUsize;
use flow_domain::{BranchRole, ElementId, FlowSource};
use xml::{attribute::OwnedAttribute, common::TextPosition};

pub(super) struct OutgoingRules {
    position: TextPosition,
    default: Option<ElementId>,
    outgoing: BTreeMap<ElementId, NonZeroUsize>,
    text: Option<String>,
    count: usize,
    activity: bool,
}

impl OutgoingRules {
    pub(super) fn read(
        attrs: &[OwnedAttribute],
        position: TextPosition,
        activity: bool,
    ) -> Result<Self, XmlRejection> {
        let default = attribute(attrs, "default")
            .map(ElementId::parse)
            .transpose()
            .map_err(|_| XmlRejection::InvalidDefault)?;
        Ok(Self {
            position,
            default,
            outgoing: BTreeMap::new(),
            text: None,
            count: 0,
            activity,
        })
    }

    pub(super) fn start(
        &mut self,
        tag: &super::StartTag<'_>,
        depth: usize,
    ) -> Result<(), XmlRejection> {
        if self.text.is_some() {
            return Err(XmlRejection::InvalidOutgoing);
        }
        if tag.depth == depth + 1
            && tag.name.namespace.as_deref() == Some(super::MODEL)
            && tag.name.local_name == "outgoing"
        {
            self.text = Some(String::new());
        }
        Ok(())
    }

    pub(super) fn append(&mut self, value: &str) {
        if let Some(text) = &mut self.text {
            text.push_str(value);
        }
    }

    pub(super) fn end(&mut self) -> Result<(), XmlRejection> {
        if let Some(text) = self.text.take() {
            let id = ElementId::parse(text.trim()).map_err(|_| XmlRejection::InvalidOutgoing)?;
            let rank =
                NonZeroUsize::new(self.outgoing.len() + 1).ok_or(XmlRejection::InvalidOutgoing)?;
            if self.outgoing.insert(id, rank).is_some() {
                return Err(XmlRejection::InvalidOutgoing);
            }
        }
        Ok(())
    }

    pub(super) fn resolve(
        &mut self,
        source: ElementId,
        id: &ElementId,
    ) -> Result<FlowSource, XmlFailure> {
        let is_default = self.default.as_ref() == Some(id);
        if is_default {
            self.default = None;
        }
        if self.activity {
            return Ok(if is_default {
                FlowSource::ActivityDefault(source)
            } else {
                FlowSource::Node(source)
            });
        }
        self.count += 1;
        let document = NonZeroUsize::new(self.count)
            .ok_or(XmlFailure::at(XmlRejection::InvalidOutgoing, self.position))?;
        let outgoing = self.outgoing.get(id).copied();
        if !self.outgoing.is_empty() && outgoing.is_none() {
            return Err(XmlFailure::at(XmlRejection::InvalidOutgoing, self.position));
        }
        let role = if is_default {
            BranchRole::Default
        } else {
            BranchRole::Regular
        };
        Ok(FlowSource::Branch {
            id: source,
            role,
            document,
            outgoing,
        })
    }

    pub(super) fn finish(self) -> Result<(), XmlFailure> {
        if self.default.is_some() {
            return Err(XmlFailure::at(XmlRejection::InvalidDefault, self.position));
        }
        if !self.outgoing.is_empty() && self.outgoing.len() != self.count {
            return Err(XmlFailure::at(XmlRejection::InvalidOutgoing, self.position));
        }
        Ok(())
    }
}
