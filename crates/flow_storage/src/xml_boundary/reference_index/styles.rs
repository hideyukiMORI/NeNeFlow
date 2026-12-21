use super::{Element, ReferenceIndex, StartTag, XmlRejection, attribute};
use crate::xml_boundary::{BPMNDI, DC};
use alloc::string::String;
use flow_domain::{ElementId, LabelStyle};

pub(crate) const FLAGS: [&str; 4] = ["isBold", "isItalic", "isUnderline", "isStrikeThrough"];

fn font(id: ElementId, tag: &StartTag<'_>) -> Option<LabelStyle> {
    let mut flags = [None; 4];
    for (flag, key) in flags.iter_mut().zip(FLAGS) {
        *flag = match attribute(tag.attrs, key) {
            Some("true") => Some(true),
            Some("false") => Some(false),
            None => None,
            Some(_) => return None,
        };
    }
    LabelStyle::new(
        id,
        attribute(tag.attrs, "name").map(String::from),
        attribute(tag.attrs, "size").map(String::from),
        flags,
    )
}
impl ReferenceIndex {
    pub(super) fn record_style(&mut self, tag: &StartTag<'_>) -> Result<bool, XmlRejection> {
        match (
            tag.depth,
            tag.name.namespace.as_deref(),
            tag.name.local_name.as_str(),
        ) {
            (3, Some(BPMNDI), "BPMNLabelStyle") => {
                self.style = self.register(tag.attrs, Element::Other)?;
                Ok(self.style.is_some())
            }
            (4, Some(DC), "Font") => {
                let Some(style) = self.style.take().and_then(|id| font(id, tag)) else {
                    return Ok(false);
                };
                self.styles.push(style);
                Ok(true)
            }
            _ => Ok(false),
        }
    }
}
