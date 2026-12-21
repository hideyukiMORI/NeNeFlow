use super::{ElementId, MODEL, StartTag};
use alloc::string::String;

pub(super) struct Pending {
    pub id: ElementId,
    pub task: ElementId,
    pub scope: usize,
    pub input: bool,
    pub depth: usize,
    source: Option<String>,
    target: Option<String>,
    valid: bool,
    reading: bool,
}
impl Pending {
    pub fn new(id: ElementId, owner: (&ElementId, usize), depth: usize, input: bool) -> Self {
        Self {
            id,
            task: owner.0.clone(),
            scope: owner.1,
            depth,
            input,
            source: None,
            target: None,
            valid: true,
            reading: false,
        }
    }
    pub fn child(&mut self, tag: &StartTag<'_>) {
        if tag.depth != self.depth + 1 || tag.name.namespace.as_deref() != Some(MODEL) {
            self.valid = false;
            return;
        }
        match tag.name.local_name.as_str() {
            "sourceRef" if self.source.is_none() && self.target.is_none() => {
                self.source = Some(String::new())
            }
            "targetRef" if self.target.is_none() => self.target = Some(String::new()),
            _ => self.valid = false,
        }
        self.reading = true;
    }
    pub fn text(&mut self, value: &str) {
        if !self.reading {
            self.valid &= value.trim().is_empty();
            return;
        }
        if let Some(s) = self.target.as_mut().or(self.source.as_mut()) {
            if s.len() + value.len() <= crate::xml_boundary::VALUE {
                s.push_str(value);
            } else {
                self.valid = false;
            }
        }
    }
    pub fn close_child(&mut self) {
        self.reading = false;
    }

    pub fn endpoints(&self) -> Option<(ElementId, Option<ElementId>)> {
        if !self.valid {
            return None;
        }
        let target = ElementId::parse(self.target.as_ref()?.trim()).ok()?;
        let source = self
            .source
            .as_ref()
            .map(|s| ElementId::parse(s.trim()))
            .transpose()
            .ok()?;
        if self.input {
            Some((source?, Some(target)))
        } else {
            Some((target, source))
        }
    }
}
