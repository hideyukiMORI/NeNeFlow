use super::{OutgoingRules, XmlFailure, XmlRejection, attribute};
use alloc::string::String;
use flow_domain::{ElementId, Expression, FlowSource, SequenceFlow};
use xml::attribute::OwnedAttribute;
use xml::common::TextPosition;

pub(super) struct Connection {
    pub(super) message: bool,
    pub(super) message_ref: Option<ElementId>,
    pub(super) parent: Option<ElementId>,
    pub(super) id: ElementId,
    pub(super) source: ElementId,
    pub(super) target: ElementId,
    pub(super) position: TextPosition,
    name: Option<String>,
    immediate: Option<bool>,
    condition_id: Option<ElementId>,
    text: Option<String>,
    language: Option<String>,
}

impl Connection {
    pub(super) fn read(
        id: ElementId,
        attrs: &[OwnedAttribute],
        position: TextPosition,
    ) -> Result<Self, XmlRejection> {
        let source = attribute(attrs, "sourceRef").ok_or(XmlRejection::MissingSource)?;
        let target = attribute(attrs, "targetRef").ok_or(XmlRejection::MissingTarget)?;
        Ok(Self {
            message: false,
            message_ref: None,
            parent: None,
            id,
            source: ElementId::parse(source).map_err(|_| XmlRejection::InvalidSource)?,
            target: ElementId::parse(target).map_err(|_| XmlRejection::InvalidTarget)?,
            position,
            name: attribute(attrs, "name").map(String::from),
            immediate: attribute(attrs, "isImmediate").and_then(|s| s.parse().ok()),
            condition_id: None,
            text: None,
            language: None,
        })
    }

    pub(super) fn begin(&mut self, attrs: &[OwnedAttribute]) -> Result<(), XmlRejection> {
        if self.text.is_some() {
            return Err(XmlRejection::DuplicateCondition);
        }
        self.condition_id = attribute(attrs, "id")
            .map(ElementId::parse)
            .transpose()
            .map_err(|_| XmlRejection::InvalidId)?;
        self.text = Some(String::new());
        self.language = attribute(attrs, "language").map(String::from);
        Ok(())
    }

    pub(super) fn append(&mut self, value: &str) {
        if let Some(text) = &mut self.text {
            text.push_str(value);
        }
    }

    pub(super) fn validate(
        &self,
        ids: &alloc::collections::BTreeMap<ElementId, super::Element>,
        multiple: bool,
    ) -> Result<(), XmlFailure> {
        use flow_domain::NodeKind;
        let Some(super::Element::Node(a)) = ids.get(&self.source) else {
            return Err(XmlFailure::at(XmlRejection::InvalidSource, self.position));
        };
        let Some(super::Element::Node(b)) = ids.get(&self.target) else {
            return Err(XmlFailure::at(XmlRejection::InvalidTarget, self.position));
        };
        if !self.message && !a.can_start_flow() {
            return Err(XmlFailure::at(XmlRejection::InvalidSource, self.position));
        }
        let valid = if self.message {
            self.source != self.target
                && (a.message_to(*b)
                    || (multiple && a.message_to(NodeKind::Pool) && NodeKind::Pool.message_to(*b)))
        } else {
            *a != NodeKind::Pool && *b != NodeKind::Pool && b.can_end_flow()
        };
        if !valid {
            return Err(XmlFailure::at(XmlRejection::InvalidTarget, self.position));
        }
        Ok(())
    }

    pub(super) fn into_flow(
        self,
        rules: Option<&mut OutgoingRules>,
    ) -> Result<SequenceFlow, XmlFailure> {
        let source = match rules.filter(|_| !self.message) {
            Some(branch) => branch.resolve(self.source, &self.id)?,
            None => FlowSource::Node(self.source),
        };
        let expression = self.text.map(|text| Expression::new(text, self.language));
        let flow = SequenceFlow::new(self.id, source, self.target, expression)
            .with_name(self.name)
            .with_parent(self.parent);
        Ok(if self.message {
            flow.as_message(self.message_ref)
        } else {
            flow.with_sequence_attributes(self.immediate, self.condition_id)
        })
    }
}
