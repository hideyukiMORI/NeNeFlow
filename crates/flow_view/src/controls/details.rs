use super::Controls;
use crate::{
    action::Action, input::Input, modal::Modal, parameter_details::ParameterDetails,
    parameter_prompt::ParameterPrompt,
};
use flow_domain::Edit;

impl Controls {
    pub(super) fn details_action(&mut self, m: &mut Modal, action: Action) {
        let Some(p) = m.parameters.as_mut() else {
            return;
        };
        let Some(e) = self.drawing() else { return };
        let t = e.text();
        if action == Action::IoDetails {
            p.details = ParameterDetails::new(e, p);
        } else if p.prompt().is_some() {
            self.finish_detail(m, action);
            return;
        } else if action == Action::Dismiss {
            p.details = None;
        } else if matches!(action, Action::Accept | Action::IoDelete) {
            self.start_detail(m, action);
            return;
        } else {
            p.cursor_mut().select(action);
        }
        m.title = if p.details.is_some() {
            t.edit
        } else {
            p.title(t)
        };
        m.message = p.heading().into();
        self.focus = p.focus();
    }

    fn start_detail(&mut self, m: &mut Modal, action: Action) {
        let Some(d) = m.parameters.as_mut().and_then(|p| p.details.as_mut()) else {
            return;
        };
        let field = if action == Action::IoDelete {
            ParameterPrompt::Remove
        } else {
            ParameterPrompt::FIELDS[d.cursor.chosen]
        };
        d.prompt = Some(field);
        m.title = field.title(self.text());
        m.message = d.heading.clone();
        self.focus = match field {
            ParameterPrompt::Name | ParameterPrompt::State => {
                m.input = Some(Input::new(field.value(&d.item).unwrap_or("").into()));
                Action::Field
            }
            ParameterPrompt::Collection => {
                m.choice = d.item.collection;
                Action::Accept
            }
            ParameterPrompt::Remove => {
                m.message = alloc::format!(
                    "{}\n{}",
                    d.heading,
                    d.item.name.as_deref().unwrap_or(self.text().io_unnamed)
                );
                Action::Dismiss
            }
        };
    }

    fn finish_detail(&mut self, m: &mut Modal, action: Action) {
        let Some(p) = m.parameters.as_mut() else {
            return;
        };
        let Some(e) = self.drawing() else { return };
        let Some(d) = p.details.as_ref() else { return };
        let Some(field) = d.prompt else { return };
        let mut rejected = false;
        if action == Action::Accept {
            let text = m.input.as_ref().map(|v| v.text.as_str());
            if m.input.as_ref().is_some_and(|v| v.overflow) {
                return;
            }
            if !p.writable(e)
                || p.item(e).as_ref() != Some(&d.item)
                || !e.apply(crate::Drawing::Edit(Edit::ChangeParameter {
                    task: &p.task,
                    id: &d.item.id,
                    change: field.change(text, m.choice, &d.item),
                }))
            {
                rejected = true;
            } else {
                p.refresh(e);
            }
        }
        if let Some(d) = p.details.as_mut() {
            d.prompt = None;
            if rejected {
                let reason = if e.notice.is_empty() {
                    e.text().read_only
                } else {
                    e.notice
                };
                d.reason = Some(reason);
                d.protected = Some(reason);
            }
        }
        m.input = None;
        m.choice = None;
        m.title = if p.details.is_some() {
            e.text().edit
        } else {
            p.title(e.text())
        };
        m.message = p.heading().into();
        self.focus = p.focus();
    }
}
