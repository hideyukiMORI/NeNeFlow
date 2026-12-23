use super::{ElementId, MODEL, StartTag, attribute};
use crate::xml_boundary::IoReference;
use alloc::{string::String, vec::Vec};
use flow_domain::{IoParameter, IoSet, IoSpecification};

/// タスク直下の仕様だけを収集し、集合を閉じるごとに参照の順序を確定する。
pub(super) struct Io {
    id: Option<ElementId>,
    inputs: Vec<IoParameter>,
    outputs: Vec<IoParameter>,
    input_sets: Vec<IoSet>,
    output_sets: Vec<IoSet>,
    member: Option<String>,
    kind: Option<IoReference>,
}

impl Io {
    pub fn new(id: Option<ElementId>) -> Self {
        Self {
            id,
            inputs: Vec::new(),
            outputs: Vec::new(),
            input_sets: Vec::new(),
            output_sets: Vec::new(),
            member: None,
            kind: None,
        }
    }
    pub fn start(&mut self, tag: &StartTag<'_>) -> Option<()> {
        if tag.name.namespace.as_deref() != Some(MODEL) {
            return None;
        }
        let id = attribute(tag.attrs, "id")
            .map(ElementId::parse)
            .transpose()
            .ok()?;
        let name = attribute(tag.attrs, "name").map(String::from);
        let local = tag.name.local_name.as_str();
        match (tag.depth, local) {
            (5, "dataInput" | "dataOutput") if self.input_sets.is_empty() => {
                let collection = attribute(tag.attrs, "isCollection")
                    .map(str::parse)
                    .transpose()
                    .ok()?;
                let item = IoParameter {
                    id: id?,
                    name,
                    collection,
                };
                if local == "dataOutput" {
                    self.outputs.push(item);
                } else if self.outputs.is_empty() {
                    self.inputs.push(item);
                } else {
                    return None;
                }
            }
            (5, "inputSet" | "outputSet") => {
                let set = IoSet::new(id, name);
                self.kind = None;
                if local == "outputSet" {
                    self.output_sets.push(set);
                } else if self.output_sets.is_empty() {
                    self.input_sets.push(set);
                } else {
                    return None;
                }
            }
            (6, name) if !self.input_sets.is_empty() => {
                let kind = IoReference::named(self.output_sets.is_empty(), name)?;
                if self.kind.is_some_and(|last| last > kind) {
                    return None;
                }
                self.kind = Some(kind);
                self.member = Some(String::new())
            }
            _ => return None,
        }
        Some(())
    }

    pub fn text(&mut self, text: &str) -> bool {
        let Some(value) = &mut self.member else {
            return text.trim().is_empty();
        };
        if value.len() + text.len() > crate::xml_boundary::VALUE {
            return false;
        }
        value.push_str(text);
        true
    }

    pub fn close_member(&mut self) -> Option<()> {
        let value = self.member.take()?;
        let set = self
            .output_sets
            .last_mut()
            .or_else(|| self.input_sets.last_mut())?;
        self.kind?.append(set, ElementId::parse(value.trim()).ok()?);
        Some(())
    }

    pub fn finish(self) -> Option<IoSpecification> {
        IoSpecification::new(
            self.id,
            (self.inputs, self.input_sets),
            (self.outputs, self.output_sets),
        )
    }
}
