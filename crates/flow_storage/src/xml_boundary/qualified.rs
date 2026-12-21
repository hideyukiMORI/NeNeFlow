use super::{BPMNDI, MODEL};
use alloc::string::String;
use xml::{attribute::OwnedAttribute, name::OwnedName, namespace::Namespace};

/// この文書の QName だけを既存の ID 参照に渡す。別文書へのリンクはたどらない。
pub(crate) struct Qualified(Option<String>);

fn attribute(name: &OwnedName, key: &str) -> bool {
    matches!(
        (name.namespace.as_deref(), name.local_name.as_str(), key),
        (
            Some(BPMNDI),
            "BPMNPlane" | "BPMNShape" | "BPMNEdge",
            "bpmnElement"
        ) | (Some(BPMNDI), "BPMNEdge", "sourceElement" | "targetElement")
            | (Some(BPMNDI), "BPMNLabel", "labelStyle")
            | (Some(MODEL), "participant", "processRef")
            | (Some(MODEL), "messageFlow", "sourceRef" | "targetRef")
    )
}
impl Qualified {
    pub(crate) fn new() -> Self {
        Self(None)
    }

    pub(crate) fn owns(&self, uri: &str) -> bool {
        !uri.is_empty() && self.0.as_deref() == Some(uri)
    }
    pub(crate) fn attributes(
        &mut self,
        name: &OwnedName,
        ns: &Namespace,
        attrs: &mut [OwnedAttribute],
    ) {
        if self.0.is_none() {
            self.0 = Some(
                attrs
                    .iter()
                    .find(|a| a.name.namespace.is_none() && a.name.local_name == "targetNamespace")
                    .map_or_else(String::new, |a| a.value.clone()),
            );
            return;
        }
        for attr in attrs {
            if attr.name.namespace.is_none() && attribute(name, &attr.name.local_name) {
                self.resolve(ns, &mut attr.value);
            }
        }
    }

    pub(super) fn resolve(&self, ns: &Namespace, text: &mut String) {
        if let Some((prefix, id)) = text.trim().split_once(':')
            && !prefix.is_empty()
            && !id.is_empty()
            && !id.contains(':')
            && ns.get(prefix).is_some_and(|uri| self.owns(uri))
        {
            *text = String::from(id);
        }
    }
}
