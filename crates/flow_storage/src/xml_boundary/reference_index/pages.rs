use super::{ReferenceIndex, XmlFailure, XmlRejection, check_request};
use crate::xml_boundary::{BPMNDI, MODEL, reader};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec,
    vec::Vec,
};
use flow_domain::{DiagramRejection, Process};
use xml::{common::TextPosition, reader::XmlEvent};

/// 同じ文書の図ごとに参照を閉じる。協調図と単一プロセスは常に従来の一つの索引。
pub(in crate::xml_boundary) struct Pages {
    indexes: Vec<ReferenceIndex>,
    current: usize,
    processes: usize,
    diagrams: usize,
    collaboration: bool,
}

impl Pages {
    pub(in crate::xml_boundary) fn new() -> Self {
        Self {
            indexes: vec![ReferenceIndex::new()],
            current: 0,
            processes: 0,
            diagrams: 0,
            collaboration: false,
        }
    }
    pub(in crate::xml_boundary) fn active(&mut self) -> &mut ReferenceIndex {
        &mut self.indexes[self.current]
    }

    pub(in crate::xml_boundary) fn select(
        &mut self,
        event: &XmlEvent,
        bytes: &[u8],
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), XmlRejection> {
        let XmlEvent::StartElement { name, .. } = event else {
            return Ok(());
        };
        self.current = 0;
        match (name.namespace.as_deref(), name.local_name.as_str()) {
            (Some(MODEL), "collaboration") => self.collaboration = true,
            (Some(MODEL), "process") => {
                self.processes += 1;
                if self.processes == 2 && !self.collaboration {
                    self.collaboration = shared_index(bytes, cancelled)?;
                }
                if self.processes > 1 && !self.collaboration {
                    self.current = self.indexes.len();
                    self.indexes.push(ReferenceIndex::new());
                }
            }
            (Some(BPMNDI), "BPMNDiagram") => {
                if self.indexes.len() > 1 {
                    if self.diagrams >= self.indexes.len() {
                        return Err(XmlRejection::ProcessCount);
                    }
                    self.current = self.diagrams;
                }
                self.diagrams += 1;
            }
            _ => {}
        }
        Ok(())
    }

    fn prepare(
        &mut self,
        at: TextPosition,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), XmlFailure> {
        let mut targets = BTreeMap::new();
        let mut ids = BTreeSet::new();
        for p in &self.indexes {
            check_request(cancelled, at)?;
            if !p.scopes.own_plane(p.process_id.as_ref()) {
                return Err(XmlFailure::at(XmlRejection::ProcessCount, at));
            }
            if p.ids.keys().any(|id| !ids.insert(id)) {
                return Err(XmlFailure::at(XmlRejection::DuplicateId, at));
            }
            targets.extend(p.calls.targets());
        }
        for p in &mut self.indexes {
            p.calls.share(&targets);
        }
        Ok(())
    }

    pub(in crate::xml_boundary) fn finish(
        mut self,
        cancelled: &dyn Fn() -> bool,
        at: TextPosition,
    ) -> Result<Process, XmlFailure> {
        if self.indexes.len() > 1 {
            self.prepare(at, cancelled)?;
        }
        let mut indexes = self.indexes.into_iter();
        let first = indexes
            .next()
            .ok_or(XmlFailure::at(XmlRejection::ProcessCount, at))?;
        let root = first.finish(cancelled, at)?;
        if indexes.len() == 0 {
            return Ok(root);
        }
        let diagrams = indexes
            .map(|page| page.finish(cancelled, at))
            .collect::<Result<Vec<_>, _>>()?;
        root.with_process_diagrams(diagrams).map_err(|reason| {
            let code = if matches!(reason, DiagramRejection::DuplicateId(_)) {
                XmlRejection::DuplicateId
            } else {
                XmlRejection::ProcessCount
            };
            XmlFailure::at(code, at)
        })
    }
}

// 二つ目の process の後ろに collaboration が置かれる場合も単一の協調図として扱う。
// 先読みではモデルを作らない。要素と属性の解釈は XmlBoundary のみ。
fn shared_index(bytes: &[u8], cancelled: &dyn Fn() -> bool) -> Result<bool, XmlRejection> {
    let mut limits = crate::xml_boundary::XmlBoundary::new();
    let mut processes = 0;
    let mut diagrams = 0;
    for event in reader(bytes) {
        if cancelled() {
            return Err(XmlRejection::Cancelled);
        }
        match event.map_err(|_| XmlRejection::Syntax)? {
            XmlEvent::Doctype { .. } => return Err(XmlRejection::Doctype),
            XmlEvent::StartElement {
                name,
                attributes,
                namespace,
            } => {
                limits.start(&name, &attributes, &namespace)?;
                match (
                    limits.depth,
                    name.namespace.as_deref(),
                    name.local_name.as_str(),
                ) {
                    (2, Some(MODEL), "collaboration") => return Ok(true),
                    (2, Some(MODEL), "process") => processes += 1,
                    (2, Some(BPMNDI), "BPMNDiagram") => diagrams += 1,
                    _ => {}
                }
            }
            XmlEvent::EndElement { .. } => limits.depth -= 1,
            XmlEvent::Characters(_)
            | XmlEvent::CData(_)
            | XmlEvent::Whitespace(_)
            | XmlEvent::Comment(_)
            | XmlEvent::ProcessingInstruction { .. }
            | XmlEvent::StartDocument { .. }
            | XmlEvent::EndDocument => {}
        }
    }
    if diagrams != processes {
        return Err(XmlRejection::ProcessCount);
    }
    Ok(false)
}
