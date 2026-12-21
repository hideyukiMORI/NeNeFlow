use super::{ReferenceIndex, StartTag, attribute};
use crate::xml_boundary::{SCHEMA, XSI};
use flow_domain::{Declaration, Participant};

impl ReferenceIndex {
    pub(super) fn declaration(&mut self, tag: &StartTag<'_>) {
        match (tag.depth, tag.name.local_name.as_str()) {
            (1, "definitions")
                if tag.attrs.iter().any(|a| {
                    a.name.local_name == "schemaLocation"
                        && a.name.namespace.as_deref() == Some(XSI)
                        && a.value == SCHEMA
                }) =>
            {
                self.declarations.insert(Declaration::StandardSchema);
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
        let bounds = self.shapes.remove(&id)?.bounds?;
        let (collaboration, before_process) = self.collaboration.take()?;
        if id.as_str().starts_with("FlowDI_") || collaboration.as_str().starts_with("FlowDI_") {
            return None;
        }
        Some(Participant {
            collaboration,
            before_process,
            bounds,
            name: self.local_name.take(),
            label: self.labels.remove(&id),
            style: self.label_styles.remove(&id),
            id,
        })
    }
}
