use super::{Gateway, XmlFailure, XmlRejection, attribute};
use alloc::string::String;
use flow_domain::{ElementId, Expression, FlowSource, SequenceFlow};
use xml::attribute::OwnedAttribute;
use xml::common::TextPosition;

pub(super) struct Connection {
    id: ElementId,
    pub(super) source: ElementId,
    pub(super) target: ElementId,
    pub(super) position: TextPosition,
    name: Option<String>,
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
            id,
            source: ElementId::parse(source).map_err(|_| XmlRejection::InvalidSource)?,
            target: ElementId::parse(target).map_err(|_| XmlRejection::InvalidTarget)?,
            position,
            name: attribute(attrs, "name").map(String::from),
            text: None,
            language: None,
        })
    }

    pub(super) fn begin(&mut self, attrs: &[OwnedAttribute]) -> Result<(), XmlRejection> {
        if self.text.is_some() {
            return Err(XmlRejection::DuplicateCondition);
        }
        self.text = Some(String::new());
        self.language = attribute(attrs, "language").map(String::from);
        Ok(())
    }

    pub(super) fn append(&mut self, value: &str) {
        if let Some(text) = &mut self.text {
            text.push_str(value);
        }
    }

    pub(super) fn into_flow(
        self,
        gateway: Option<&mut Gateway>,
    ) -> Result<SequenceFlow, XmlFailure> {
        let source = match gateway {
            Some(branch) => branch.resolve(self.source, &self.id)?,
            None => FlowSource::Node(self.source),
        };
        let expression = self.text.map(|text| Expression::new(text, self.language));
        Ok(SequenceFlow::new(self.id, source, self.target, expression).with_name(self.name))
    }
}
