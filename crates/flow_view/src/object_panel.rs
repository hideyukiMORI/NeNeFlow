use crate::{
    action::Action, canvas_text::CanvasText, editor::Editor, list_cursor::ListCursor,
    object_step::ObjectStep, parameter_details::ParameterDetails, tool::Tool,
};
use alloc::{format, string::String};
use flow_domain::{DataItem, Edit, ElementId, ObjectField};

pub(crate) struct ObjectPanel {
    pub(crate) cursor: ListCursor,
    pub(crate) step: ObjectStep,
    pub(crate) reference: String,
    pub(crate) item: DataItem,
    selected: ElementId,
    count: usize,
}

impl ObjectPanel {
    pub(crate) const ACTIONS: [Action; 6] = [
        Action::ListRow(0),
        Action::ListRow(1),
        Action::ListRow(2),
        Action::AddReference,
        Action::Accept,
        Action::Dismiss,
    ];
    pub(crate) fn new(e: &Editor) -> Option<Self> {
        if !e.available(Tool::Definition) {
            return None;
        }
        let DataItem::Reference { id, name, .. } = e.data_reference()? else {
            return None;
        };
        let alias = name.as_deref().unwrap_or(e.text().unset);
        Some(Self {
            cursor: ListCursor::new(3),
            step: ObjectStep::Browse,
            selected: id.clone(),
            count: e.reference_count(),
            item: e.definition()?.clone(),
            reference: format!(
                "{}   ·   {}   ·   {alias}",
                e.text().object_alias,
                id.as_str()
            ),
        })
    }
    pub(crate) fn current(&self, e: &Editor) -> bool {
        e.available(Tool::Definition)
            && e.selected.as_ref() == Some(&self.selected)
            && e.definition() == Some(&self.item)
            && self.count == e.reference_count()
    }
    pub(crate) fn browsing(&self) -> bool {
        matches!(self.step, ObjectStep::Browse)
    }
    pub(crate) fn choosing(&self) -> bool {
        matches!(self.step, ObjectStep::Edit) && self.cursor.chosen == 2
    }
    pub(crate) fn heading(&self, t: &CanvasText) -> String {
        format!(
            "{} {}    ·    ID  {}",
            t.object_scope,
            self.count,
            self.item.id().as_str()
        )
    }
    pub(crate) fn row(&self, i: usize, t: &CanvasText) -> Option<(String, String)> {
        let DataItem::Object {
            name,
            state,
            collection,
            ..
        } = &self.item
        else {
            return None;
        };
        let (label, value) = match i {
            0 => (t.name_label, name.as_deref()),
            1 => (t.io_state, state.as_ref().and_then(|s| s.name.as_deref())),
            2 => (
                t.kind,
                Some(ParameterDetails::collection_label(*collection, t)),
            ),
            _ => return None,
        };
        Some((
            label.into(),
            value
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(t.unset)
                .into(),
        ))
    }
    pub(crate) fn change<'a>(&'a self, value: &'a str, choice: Option<bool>) -> Edit<'a> {
        let text = (!value.trim().is_empty()).then_some(value);
        let field = if self.cursor.chosen == 2 {
            ObjectField::Collection(choice)
        } else if self.cursor.chosen == 1 {
            ObjectField::StateName(text)
        } else if let DataItem::Object {
            name: Some(old), ..
        } = &self.item
            && old == value
        {
            ObjectField::Name(Some(value))
        } else {
            ObjectField::Name(text)
        };
        Edit::ChangeObject {
            id: self.item.id(),
            field,
        }
    }
}
