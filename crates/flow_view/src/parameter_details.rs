use crate::{
    action::Action, canvas_text::CanvasText, editor::Editor, list_cursor::ListCursor,
    parameter_panel::ParameterPanel, parameter_prompt::ParameterPrompt,
};
use alloc::{format, string::String};
use flow_domain::IoParameter;

pub(crate) struct ParameterDetails {
    pub(crate) cursor: ListCursor,
    pub(crate) item: IoParameter,
    pub(crate) heading: String,
    pub(crate) reason: Option<&'static str>,
    pub(crate) protected: Option<&'static str>,
    pub(crate) prompt: Option<ParameterPrompt>,
}

impl ParameterDetails {
    pub(crate) const ACTIONS: [Action; 6] = [
        Action::ListRow(0),
        Action::ListRow(1),
        Action::ListRow(2),
        Action::IoDelete,
        Action::Accept,
        Action::Dismiss,
    ];
    pub(crate) fn new(e: &Editor, p: &ParameterPanel) -> Option<Self> {
        let data = &e.sheet.process;
        let item = p.item(e)?;
        let t = e.text();
        let direction = if p.properties {
            t.io_properties
        } else if p.input {
            t.io_input
        } else {
            t.io_output
        };
        let reason = (!p.writable(e) || !data.can_change_parameter(&p.task, &item.id))
            .then_some(t.read_only);
        let protected = if data.can_remove_parameter(&p.task, &item.id) {
            None
        } else if data
            .task_links(&p.task)
            .any(|link| link.slot.as_ref() == Some(&item.id))
        {
            Some(t.io_linked)
        } else {
            Some(t.io_protected)
        };
        Some(Self {
            heading: format!(
                "{direction}   ·   {} / {}",
                p.task.as_str(),
                item.id.as_str()
            ),
            item,
            reason,
            protected: reason.or(protected),
            prompt: None,
            cursor: ListCursor::new(if p.properties { 2 } else { 3 }),
        })
    }
    pub(crate) fn row(&self, i: usize, t: &CanvasText) -> Option<(String, String)> {
        if i >= self.cursor.len() {
            return None;
        }
        let field = ParameterPrompt::FIELDS.get(i)?;
        let value = if *field == ParameterPrompt::Collection {
            Self::collection_label(self.item.collection, t)
        } else {
            field
                .value(&self.item)
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(t.unset)
        };
        Some((field.title(t).into(), value.into()))
    }
    pub(crate) fn collection_label(value: Option<bool>, t: &CanvasText) -> &'static str {
        match value {
            None => t.unset,
            Some(true) => t.collection,
            Some(false) => t.single,
        }
    }
}
