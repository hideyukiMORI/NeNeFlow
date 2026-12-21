use super::{Element, ElementId, MODEL, ReferenceIndex, StartTag, XmlRejection, attribute};
use alloc::string::String;
use flow_domain::Documentation;
pub(super) struct Note {
    pub(super) depth: usize,
    owner: ElementId,
    id: Option<ElementId>,
    explicit_plain: bool,
    pub(super) text: String,
}
impl ReferenceIndex {
    pub(super) fn start_note(&mut self, tag: &StartTag<'_>) -> Result<bool, XmlRejection> {
        if self.note.is_some() {
            self.model += 1;
            return Ok(true);
        }
        if tag.name.namespace.as_deref() != Some(MODEL) || tag.name.local_name != "documentation" {
            return Ok(false);
        }
        let Some(owner) = self.owners.get(&(tag.depth - 1)).cloned() else {
            return Ok(false);
        };
        let explicit_plain = match attribute(tag.attrs, "textFormat") {
            Some("text/plain") => true,
            None => false,
            Some(_) => return Ok(false),
        };
        let id = self.register(tag.attrs, Element::Other)?;
        self.note = Some(Note {
            depth: tag.depth,
            owner,
            id,
            explicit_plain,
            text: String::new(),
        });
        Ok(true)
    }
    pub(super) fn close_note(&mut self, depth: usize) {
        self.owners.remove(&depth);
        if let Some(note) = self.note.take_if(|note| note.depth == depth) {
            self.notes
                .entry(note.owner)
                .or_default()
                .push(Documentation {
                    id: note.id,
                    explicit_plain: note.explicit_plain,
                    text: note.text.into(),
                });
        }
    }
}
