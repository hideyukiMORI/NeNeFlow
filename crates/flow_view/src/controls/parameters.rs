use super::Controls;
use crate::{action::Action, input::Input, modal::Modal};
use winsafe::co::VK;

impl Controls {
    pub(crate) fn parameter_key(&mut self, key: VK) -> bool {
        if key == VK::INSERT && self.panel().is_some() {
            return self.parameter_action(Action::Accept);
        }
        let Some(modal) = self.modal.as_mut().filter(|m| m.input.is_none()) else {
            return false;
        };
        let Some(panel) = modal.parameters.as_mut() else {
            return false;
        };
        if !panel.key(key) {
            return false;
        }
        self.hover = None;
        self.focus = panel.focus();
        true
    }

    pub(crate) fn parameter_action(&mut self, action: Action) -> bool {
        if !self.enabled(action) || !self.modal.as_ref().is_some_and(|m| m.parameters.is_some()) {
            return false;
        }
        let Some(mut m) = self.modal.take() else {
            return false;
        };
        self.focus = m.previous;
        if m.input.is_some() {
            self.finish_parameter(&mut m, action);
        } else if action == Action::Dismiss {
            return true;
        } else if let Some(p) = m.parameters.as_mut() {
            if action == Action::Accept {
                let t = self.text();
                m.title = if p.input { t.io_input } else { t.io_output };
                m.message = alloc::format!("{}   ·   {}", t.name_label, p.heading);
                m.input = Some(Input::new(alloc::string::String::new()));
                self.focus = Action::Field;
            } else {
                if let Action::IoTab(input) = action {
                    p.input = input;
                } else {
                    p.cursor_mut().select(action);
                }
                self.focus = p.focus();
            }
        }
        self.modal = Some(m);
        true
    }

    fn finish_parameter(&mut self, m: &mut Modal, action: Action) {
        let Some(p) = m.parameters.as_mut() else {
            return;
        };
        let Some(e) = self.drawing() else { return };
        if action == Action::Accept
            && let Some(field) = m.input.as_ref()
        {
            let name = field.text.trim();
            if field.overflow
                || e.selected.as_ref() != Some(&p.task)
                || e.sheet.read_only()
                || e.sheet.status != crate::FileStatus::Idle
                || !e.apply(crate::Drawing::Edit(flow_domain::Edit::AddParameter {
                    task: &p.task,
                    input: p.input,
                    name: (!name.is_empty()).then_some(name),
                }))
            {
                m.message = if e.notice.is_empty() {
                    e.text().io_locked
                } else {
                    e.notice
                }
                .into();
                self.focus = Action::Field;
                return;
            }
            p.refresh(e);
        }
        m.title = e.text().io;
        m.input = None;
        m.message = p.heading.clone();
        self.focus = p.focus();
    }
}
