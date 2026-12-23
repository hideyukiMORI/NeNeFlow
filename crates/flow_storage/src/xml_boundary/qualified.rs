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
            | (Some(MODEL), super::ERROR_EVENT, "errorRef")
            | (Some(MODEL), super::SIGNAL_EVENT, "signalRef")
            | (Some(MODEL), super::ESCALATION_EVENT, "escalationRef")
            | (Some(MODEL), super::BOUNDARY, "attachedToRef")
            | (Some(MODEL), "callActivity", "calledElement")
            | (Some(MODEL), "participant", "processRef")
            | (Some(MODEL), "group", "categoryValueRef")
            | (Some(MODEL), "dataStoreReference", "dataStoreRef")
            | (
                Some(MODEL),
                "dataObject"
                    | "dataObjectReference"
                    | "dataStore"
                    | "dataStoreReference"
                    | "dataInput"
                    | "dataOutput"
                    | "property",
                "itemSubjectRef"
            )
            | (
                Some(MODEL),
                super::MESSAGE_EVENT | super::SEND_TASK | super::RECEIVE_TASK | "messageFlow",
                "messageRef"
            )
            | (
                Some(MODEL),
                "messageFlow" | "association",
                "sourceRef" | "targetRef"
            )
    )
}
fn boolean(name: &OwnedName, key: &str) -> bool {
    use super::{DC, MANUAL_TASK, SERVICE_TASK, TASK, USER_TASK};
    match (name.namespace.as_deref(), name.local_name.as_str()) {
        (Some(MODEL), super::STANDARD_LOOP) => key == "testBefore",
        (Some(MODEL), super::MULTI_LOOP) => key == "isSequential",
        (Some(MODEL), "sequenceFlow") => key == "isImmediate",
        (Some(MODEL), super::START) => key == "isInterrupting",
        (Some(MODEL), super::BOUNDARY) => matches!(key, "cancelActivity" | "parallelMultiple"),
        (Some(MODEL), "dataObject" | "itemDefinition" | "dataInput" | "dataOutput") => {
            key == "isCollection"
        }
        (Some(MODEL), "dataStore") => key == "isUnlimited",
        (Some(MODEL), "process") => matches!(key, "isExecutable" | "isClosed"),
        (Some(MODEL), super::SUB_PROCESS) => {
            matches!(key, "isForCompensation" | "triggeredByEvent")
        }
        (Some(MODEL), super::RECEIVE_TASK) => matches!(key, "isForCompensation" | "instantiate"),
        (
            Some(MODEL),
            super::SEND_TASK
            | TASK
            | USER_TASK
            | SERVICE_TASK
            | MANUAL_TASK
            | super::BUSINESS_RULE_TASK
            | super::SCRIPT_TASK,
        ) => key == "isForCompensation",
        (Some(BPMNDI), "BPMNShape") => {
            matches!(key, "isHorizontal" | "isExpanded" | "isMarkerVisible")
        }
        (Some(DC), "Font") => super::FLAGS.contains(&key),
        _ => false,
    }
}

fn normalize_boolean(value: &mut String) {
    let canonical = match value.trim_matches([' ', '\t', '\r', '\n']) {
        "1" | "true" => "true",
        "0" | "false" => "false",
        _ => return,
    };
    if value != canonical {
        *value = String::from(canonical);
    }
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
        for attr in attrs.iter_mut().filter(|a| a.name.namespace.is_none()) {
            if attribute(name, &attr.name.local_name) {
                self.resolve(ns, &mut attr.value);
            } else if boolean(name, &attr.name.local_name) {
                normalize_boolean(&mut attr.value);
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
