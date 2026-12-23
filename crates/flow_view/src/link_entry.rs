use crate::canvas_text::CanvasText;
use alloc::{format, string::String};
use flow_domain::{DataItem, DataTarget, ElementId, Process};

pub(crate) struct LinkEntry {
    pub(crate) reference: ElementId,
    pub(crate) association: Option<ElementId>,
    label: String,
    position: String,
}

impl LinkEntry {
    pub(crate) fn new(
        p: &Process,
        item: &DataItem,
        association: Option<ElementId>,
        t: &CanvasText,
    ) -> Option<Self> {
        let DataItem::Reference {
            id, target, bounds, ..
        } = item
        else {
            return None;
        };
        let kind = match target {
            DataTarget::Object(_) => t.data_object,
            DataTarget::Store(_) => t.data_store,
        };
        let name = crate::projection::data_caption(p, item);
        let name = name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(t.io_unnamed);
        Some(Self {
            reference: id.clone(),
            association,
            label: format!("{name}    ·    {kind}"),
            position: format!("({:.0}, {:.0})", bounds.origin().x(), bounds.origin().y()),
        })
    }
    pub(crate) fn slot(item: &flow_domain::IoParameter, t: &CanvasText) -> Self {
        Self {
            reference: item.id.clone(),
            association: None,
            label: item
                .name
                .as_deref()
                .filter(|n| !n.trim().is_empty())
                .unwrap_or(t.io_unnamed)
                .into(),
            position: t.io_items.into(),
        }
    }
    pub(crate) fn row(&self) -> (String, String) {
        let id = self.reference.as_str();
        let position = &self.position;
        let detail = if let Some(link) = &self.association {
            format!("ID  {id}    ·    {}    ·    {position}", link.as_str())
        } else {
            format!("ID  {id}    ·    {position}")
        };
        (self.label.clone(), detail)
    }
}
