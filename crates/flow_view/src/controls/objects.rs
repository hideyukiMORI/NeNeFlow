use super::Controls;
use crate::{
    action::Action, input::Input, modal::Modal, object_panel::ObjectPanel, object_step::ObjectStep,
    parameter_details::ParameterDetails, tool::Tool,
};
use alloc::{format, string::String};
use flow_domain::DataItem;
use winsafe::co::VK;

impl Controls {
    pub(crate) fn object_key(&mut self, key: VK) -> bool {
        let Some(panel) = self
            .modal
            .as_mut()
            .and_then(|m| m.object.as_mut())
            .filter(|p| p.browsing())
        else {
            return false;
        };
        if key == VK::INSERT {
            return self.object_action(Action::AddReference);
        }
        if !panel.cursor.key(key) {
            return false;
        }
        self.hover = None;
        self.focus = Action::Accept;
        true
    }

    pub(crate) fn object_action(&mut self, a: Action) -> bool {
        if !self.enabled(a) || !self.modal.as_ref().is_some_and(|m| m.object.is_some()) {
            return false;
        }
        let Some(mut m) = self.modal.take() else {
            return false;
        };
        let Some(mut p) = m.object.take() else {
            return false;
        };
        self.focus = m.previous;
        let Some(e) = self.drawing() else { return true };
        if !p.current(e) {
            return true;
        }
        if a == Action::AddReference {
            e.cancel();
            e.tool = Tool::DataObject;
            e.sharing = Some(p.item.id().clone());
            self.focus = Action::Draw(Tool::Canvas);
            return true;
        }
        if a == Action::Dismiss && p.browsing() {
            return true;
        }
        if let Action::ListRow(_) = a {
            p.cursor.select(a);
            self.focus = Action::Accept;
        } else if a == Action::Accept && p.browsing() {
            self.begin_object_field(&mut m, &mut p);
        } else if a == Action::Accept && matches!(p.step, ObjectStep::Edit) {
            self.preview_object_field(&mut m, &mut p);
        } else {
            if a == Action::Accept
                && let ObjectStep::Confirm(value) = &p.step
            {
                e.apply(crate::Drawing::Edit(p.change(value, m.choice)));
            }
            if let Some(mut next) = Modal::definition(e, m.previous) {
                if let Some(list) = next.object.as_mut() {
                    list.cursor.chosen = p.cursor.chosen;
                }
                self.focus = Action::Accept;
                self.modal = Some(next);
            }
            return true;
        }
        m.object = Some(p);
        self.modal = Some(m);
        true
    }

    fn begin_object_field(&mut self, m: &mut Modal, p: &mut ObjectPanel) {
        let DataItem::Object {
            name,
            state,
            collection,
            ..
        } = &p.item
        else {
            return;
        };
        let t = self.text();
        m.message = p.heading(t);
        p.step = ObjectStep::Edit;
        if p.choosing() {
            m.choice = *collection;
            m.title = t.kind;
            self.focus = Action::Accept;
        } else {
            let (title, value) = if p.cursor.chosen == 0 {
                (t.name_label, name.as_deref())
            } else {
                (t.io_state, state.as_ref().and_then(|s| s.name.as_deref()))
            };
            m.title = title;
            m.input = Some(Input::new(value.unwrap_or("").into()));
            self.focus = Action::Field;
        }
    }

    fn preview_object_field(&mut self, m: &mut Modal, p: &mut ObjectPanel) {
        if m.input.as_ref().is_some_and(|i| i.overflow) {
            self.focus = Action::Field;
            return;
        }
        let t = self.text();
        let Some((label, old)) = p.row(p.cursor.chosen, t) else {
            return;
        };
        let raw = m.input.take().map_or_else(String::new, |i| i.text);
        let value = if p.choosing() {
            ParameterDetails::collection_label(m.choice, t)
        } else if raw.trim().is_empty() {
            t.unset
        } else {
            &raw
        };
        m.title = t.object_title;
        let clean = |s: &str| s.replace(['\r', '\n'], " ");
        m.message = format!(
            "{}\n{label}    {}\n→  {}",
            clean(&p.heading(t)),
            clean(&old),
            clean(value)
        );
        p.step = ObjectStep::Confirm(raw);
        self.focus = Action::Dismiss;
    }
}

#[cfg(test)]
mod tests;
