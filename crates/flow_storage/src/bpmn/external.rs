//! 検証済みの入力と Flow 出力の構造を逐次照合する。モデルの読み取りは XmlBoundary だけで行う。
use super::output::VERSION;
use crate::{
    ImportLimit as Limit,
    xml_boundary::{BPMNDI, DC, DI, MODEL, reader},
};
use alloc::{collections::BTreeSet, string::String, vec::Vec};
use xml::{
    attribute::OwnedAttribute,
    name::OwnedName,
    namespace::{NS_XML_URI, NS_XMLNS_URI, Namespace},
    reader::{EventReader, XmlEvent},
};

use crate::xml_boundary::{MODELER, XSI};
type Check = Result<(), Limit>;

pub(super) fn verify(source: &[u8], encoded: &[u8]) -> Check {
    let mut original = reader(source);
    let mut output = reader(encoded);
    let mut qualified = crate::xml_boundary::Qualified::new();
    let mut ids = BTreeSet::new();
    let mut text = false;
    let mut scoped_expression = false;
    loop {
        let expected = next_tag(&mut output, text, false)?;
        let input = next_tag(&mut original, text, scoped_expression)?;
        if let XmlEvent::StartElement {
            name,
            mut attributes,
            namespace,
        } = input
        {
            let XmlEvent::StartElement {
                name: other,
                attributes: canonical,
                namespace: output_namespace,
            } = expected
            else {
                return Err(Limit::Structure);
            };
            if !same(&name, &other) {
                return Err(Limit::Structure);
            }
            validate_ids(&attributes, &mut ids)?;
            qualified.attributes(&name, &namespace, &mut attributes);
            let scoped = check_namespaces(&namespace, &output_namespace, &qualified)?;
            let expression = expression_tag(name.local_name.as_str());
            scoped_expression = expression && scoped;
            attributes_match(&name, &namespace, attributes, canonical)?;
            text = expression
                || [true, false].into_iter().any(|input| {
                    crate::xml_boundary::IoReference::named(input, &name.local_name).is_some()
                })
                || matches!(
                    name.local_name.as_str(),
                    "incoming"
                        | "outgoing"
                        | "flowNodeRef"
                        | "documentation"
                        | "text"
                        | "script"
                        | "sourceRef"
                        | "targetRef"
                );
        } else if input == XmlEvent::EndDocument && expected == XmlEvent::EndDocument {
            return Ok(());
        } else if matches!(input, XmlEvent::EndElement { .. })
            && matches!(expected, XmlEvent::EndElement { .. })
        {
            // 構文検査済みなので、開始要素と閉じる位置の一致が終了名の一致も保証する。
            text = false;
            scoped_expression = false;
        } else {
            return Err(Limit::Structure);
        }
    }
}

fn next_tag(
    reader: &mut EventReader<&[u8]>,
    text: bool,
    scoped_expression: bool,
) -> Result<XmlEvent, Limit> {
    loop {
        let event = reader.next().map_err(|_| Limit::Structure)?;
        match event {
            XmlEvent::StartDocument { .. } | XmlEvent::Whitespace(_) => {}
            // 条件本文・明示順・所属は Process の再解析で照合する。
            // 式の言語を解釈せず、別名保存で失う名前空間への依存の可能性を保護する。
            XmlEvent::Characters(ref value) | XmlEvent::CData(ref value) if text => {
                if scoped_expression && value.contains(':') {
                    return Err(Limit::Extension);
                }
            }
            XmlEvent::Characters(_)
            | XmlEvent::CData(_)
            | XmlEvent::ProcessingInstruction { .. }
            | XmlEvent::Comment(_)
            | XmlEvent::Doctype { .. } => return Err(Limit::Annotation),
            XmlEvent::StartElement { .. } | XmlEvent::EndElement { .. } | XmlEvent::EndDocument => {
                return Ok(event);
            }
        }
    }
}

fn same(a: &OwnedName, b: &OwnedName) -> bool {
    a.local_name == b.local_name && a.namespace == b.namespace
}

fn validate_ids(attrs: &[OwnedAttribute], ids: &mut BTreeSet<String>) -> Check {
    if let Some(attr) = attrs
        .iter()
        .find(|a| a.name.namespace.is_none() && a.name.local_name == "id")
        && (attr.value.trim().is_empty() || !ids.insert(attr.value.clone()))
    {
        return Err(Limit::Diagram);
    }
    Ok(())
}

fn attributes_match(
    element: &OwnedName,
    ns: &Namespace,
    input: Vec<OwnedAttribute>,
    mut expected: Vec<OwnedAttribute>,
) -> Check {
    for attr in input {
        if attr.name.namespace.as_deref() == Some(XSI)
            && attr.name.local_name == "type"
            && declared_type(element, ns, &attr.value)
        {
            continue;
        }
        let i = expected
            .iter()
            .position(|a| same(&attr.name, &a.name))
            .ok_or(Limit::Attribute)?;
        let target = expected.swap_remove(i);
        if attr.value != target.value || attr.name.namespace.as_deref() == Some(XSI) {
            converted(element, ns, &attr, &target.value)?;
        }
    }
    for a in expected {
        let optional = match element.local_name.as_str() {
            "process" => a.name.local_name == "isExecutable",
            "conditionExpression" => a.name.namespace.as_deref() == Some(XSI),
            _ => element.namespace.as_deref() == Some(BPMNDI) && a.name.local_name == "id",
        };
        if !optional {
            return Err(Limit::Attribute);
        }
    }
    Ok(())
}

fn declared_type(element: &OwnedName, ns: &Namespace, value: &str) -> bool {
    match (element.namespace.as_deref(), element.local_name.as_str()) {
        (Some(DI), "waypoint") => typed(ns, value, DC, "Point"),
        (Some(MODEL), "childLaneSet") => typed(ns, value, MODEL, "tLaneSet"),
        _ => false,
    }
}

fn check_namespaces(
    ns: &Namespace,
    output: &Namespace,
    qualified: &crate::xml_boundary::Qualified,
) -> Result<bool, Limit> {
    use crate::xml_boundary::BPSIM;
    if output.get("bpsim") == Some(BPSIM) && ns.get("bpsim") != Some(BPSIM) {
        return Err(Limit::Extension);
    }
    if ns.iter().any(|(prefix, uri)| {
        if uri == BPSIM {
            return prefix != "bpsim" || output.get("bpsim") != Some(BPSIM);
        }
        !matches!(
            uri,
            "" | NS_XML_URI | NS_XMLNS_URI | MODEL | BPMNDI | DC | DI | XSI
        ) && !qualified.owns(uri)
            && !(uri == MODELER && output.get("modeler") == Some(MODELER))
    }) {
        return Err(Limit::Extension);
    }
    Ok(ns.iter().any(|(prefix, uri)| {
        qualified.owns(uri) || (uri == MODELER && output.get(prefix) != Some(uri))
    }))
}

fn typed(ns: &Namespace, value: &str, uri: &str, local: &str) -> bool {
    let (prefix, kind) = match value.split_once(':') {
        Some(("", _)) => return false,
        Some(pair) => pair,
        None => ("", value),
    };
    kind == local && ns.get(prefix) == Some(uri)
}

fn converted(element: &OwnedName, ns: &Namespace, attr: &OwnedAttribute, target: &str) -> Check {
    let key = attr.name.local_name.as_str();
    let value = attr.value.as_str();
    match (
        element.namespace.as_deref(),
        element.local_name.as_str(),
        key,
    ) {
        (Some(MODEL), "definitions", "targetNamespace") => {
            if (!value.is_empty() && value.trim().is_empty())
                || (value.starts_with("urn:neneflow:") && value != VERSION)
            {
                return Err(Limit::Version);
            }
        }
        (Some(MODEL), "definitions", "schemaLocation") if value == target => {}
        (Some(MODEL), "dataStore", "capacity")
            if flow_domain::StoreAttributes::integer(value).as_deref() == Some(target) => {}
        (Some(BPMNDI), _, "id") => {}
        // 元の図形 ID と両端の一致は ReferenceIndex が検査済み。
        (Some(BPMNDI), "BPMNEdge", "sourceElement" | "targetElement") => {}
        (Some(MODEL), tag, "type") if expression_tag(tag) => {
            if !typed(ns, value, MODEL, "tFormalExpression") {
                return Err(Limit::Attribute);
            }
        }
        (Some(DC | DI), _, "x" | "y" | "width" | "height") => {
            let number = |s: &str| s.trim().parse::<f64>().map_err(|_| Limit::Diagram);
            if number(value)? != number(target)? {
                return Err(Limit::Diagram);
            }
        }
        (Some(BPMNDI), _, _) => return Err(Limit::Diagram),
        _ => return Err(Limit::Attribute),
    }
    Ok(())
}

fn expression_tag(tag: &str) -> bool {
    use crate::xml_boundary::{CYCLE, DATE, DURATION, EVENT_CONDITION};
    matches!(
        tag,
        "conditionExpression" | DATE | DURATION | CYCLE | EVENT_CONDITION
    )
}
