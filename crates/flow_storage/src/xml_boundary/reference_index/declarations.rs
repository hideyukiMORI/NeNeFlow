use super::{ReferenceIndex, StartTag, attribute};
use crate::xml_boundary::{RELATIVE_SCHEMA, SCHEMA, XSI};
use flow_domain::{Declaration, Participant};

pub(super) fn trigger(tag: &StartTag<'_>) -> flow_domain::SubprocessTrigger {
    use flow_domain::SubprocessTrigger;
    match attribute(tag.attrs, "triggeredByEvent") {
        None => SubprocessTrigger::Implicit,
        Some("false") => SubprocessTrigger::Normal,
        Some("true") => SubprocessTrigger::Event,
        Some(_) => SubprocessTrigger::Invalid,
    }
}

pub(super) fn direction(tag: &StartTag<'_>) -> Option<flow_domain::GatewayDirection> {
    use flow_domain::GatewayDirection as D;
    let value = attribute(tag.attrs, "gatewayDirection")?;
    [D::Diverging, D::Converging, D::Mixed, D::Unspecified]
        .into_iter()
        .find(|d| crate::xml_boundary::direction_name(*d) == value)
}

impl ReferenceIndex {
    pub(super) fn declaration(&mut self, tag: &StartTag<'_>) {
        match (tag.depth, tag.name.local_name.as_str()) {
            (1, "definitions") => {
                if tag.bpsim {
                    self.declarations.insert(Declaration::BpsimNamespace);
                }
                if attribute(tag.attrs, "typeLanguage") == Some(crate::xml_boundary::TYPE_LANGUAGE)
                {
                    self.declarations.insert(Declaration::XmlSchemaTypes);
                }
                if let Some(attr) = tag.attrs.iter().find(|a| {
                    a.name.local_name == "schemaLocation"
                        && a.name.namespace.as_deref() == Some(XSI)
                }) {
                    let declaration = match attr.value.as_str() {
                        SCHEMA => Declaration::StandardSchema,
                        RELATIVE_SCHEMA => Declaration::RelativeSchema,
                        _ => return,
                    };
                    self.declarations.insert(declaration);
                }
            }
            (2, "process") => {
                if attribute(tag.attrs, "processType") == Some("None") {
                    self.declarations.insert(Declaration::ProcessTypeNone);
                }
                if attribute(tag.attrs, "isClosed") == Some("false") {
                    self.declarations.insert(Declaration::OpenProcess);
                }
            }
            (3, "extensionElements") if self.process.is_some() => {
                self.declarations.insert(Declaration::EmptyExtensions);
            }
            _ => {}
        }
    }
    pub(super) fn take_participant(&mut self) -> Option<Participant> {
        let id = self.local.take()?;
        let shape = self.shapes.remove(&id)?;
        let bounds = shape.bounds?;
        let (collaboration, before_process) = self.collaboration.take()?;
        if id.as_str().starts_with("FlowDI_") || collaboration.as_str().starts_with("FlowDI_") {
            return None;
        }
        Some(Participant {
            collaboration,
            before_process,
            horizontal: shape.horizontal,
            bounds,
            name: self.local_name.take(),
            label: self.labels.remove(&id),
            id,
        })
    }
}
