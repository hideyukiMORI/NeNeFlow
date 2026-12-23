use super::Controls;
use crate::{action::Action, input::Input, modal::Modal};
use winsafe::co::VK;

impl Controls {
    pub(crate) fn parameter_key(&mut self, key: VK) -> bool {
        let Some(p) = self.panel() else { return false };
        if let Some(a) = p.shortcut(key) {
            return self.parameter_action(a);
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
        if let Some(links) = panel.links.as_mut()
            && let Some(e) = self.editor.as_ref()
        {
            links.check(e);
        }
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
        if action == Action::IoLocate {
            self.locate_association(&m);
            return true;
        }
        if action == Action::Dismiss && m.panel().is_some_and(|p| p.replacing()) {
            return true;
        }
        if matches!(action, Action::Set(_))
            || m.parameters.as_ref().is_some_and(|p| p.sets.is_some())
        {
            self.set_action(&mut m, action);
        } else if action == Action::IoDetails
            || m.parameters.as_ref().is_some_and(|p| p.details.is_some())
        {
            self.details_action(&mut m, action);
        } else if action == Action::IoLinks
            || m.parameters.as_ref().is_some_and(|p| p.links.is_some())
        {
            self.association_action(&mut m, action);
        } else if m.input.is_some() {
            self.finish_parameter(&mut m, action);
        } else if action == Action::Dismiss {
            return true;
        } else {
            self.list_action(&mut m, action);
        }
        self.modal = Some(m);
        true
    }

    fn locate_association(&mut self, m: &Modal) {
        let size = (self.width, self.height);
        if let Some(id) = m.panel().and_then(|p| p.links.as_ref()?.located())
            && let Some(e) = self.drawing()
            && e.sheet.process.visible_data_links().any(|l| &l.id == id)
        {
            e.locate_link(id.clone(), size);
            self.focus = Action::Draw(crate::tool::Tool::Canvas);
        }
    }
    fn list_action(&mut self, m: &mut Modal, action: Action) {
        if let Some(p) = m.parameters.as_mut() {
            if action == Action::Properties {
                p.properties = !p.properties;
                m.title = p.title(self.text());
                self.focus = p.focus();
            } else if action == Action::Accept {
                let t = self.text();
                m.title = if p.properties {
                    t.io_properties
                } else if p.input {
                    t.io_input
                } else {
                    t.io_output
                };
                m.message = alloc::format!("{}   ·   {}", t.name_label, p.heading);
                m.input = Some(Input::new(alloc::string::String::new()));
                self.focus = Action::Field;
            } else {
                if let Action::IoTab(input) = action {
                    p.select_tab(input);
                } else {
                    p.cursor_mut().select(action);
                }
                self.focus = p.focus();
            }
        }
    }

    fn association_action(&mut self, m: &mut Modal, action: Action) {
        let Some(p) = m.parameters.as_mut() else {
            return;
        };
        let Some(e) = self.drawing() else { return };
        if action == Action::IoLinks {
            p.links = crate::association_panel::AssociationPanel::new(e, p);
        } else if action == Action::Dismiss {
            if let Some(links) = p.links.as_mut()
                && links.confirming
            {
                links.confirming = false;
            } else {
                p.links = None;
            }
        } else if action == Action::Accept {
            if let Some(message) = p.submit_link(e) {
                m.title = if p.replacing() {
                    e.text().io_confirm_reconnect
                } else {
                    e.text().io_confirm_unlink
                };
                m.message = message;
                self.focus = Action::Dismiss;
                return;
            }
        } else {
            if let Action::IoTab(left) = action {
                p.select_tab(left);
            } else {
                p.cursor_mut().select(action);
            }
            if let Some(links) = p.links.as_mut() {
                links.check(e);
            }
        }
        m.title = if p.replacing() {
            e.text().io_reconnect
        } else if p.links.is_some() {
            e.text().io_links
        } else {
            p.title(e.text())
        };
        m.message = p.heading().into();
        self.focus = p.focus();
    }

    fn finish_parameter(&mut self, m: &mut Modal, action: Action) {
        let Some(p) = m.parameters.as_mut() else {
            return;
        };
        let Some(e) = self.drawing() else { return };
        if action == Action::Accept
            && let Some(field) = m.input.as_ref()
        {
            let trimmed = field.text.trim();
            let name = (!trimmed.is_empty()).then_some(trimmed);
            let edit = if p.properties {
                flow_domain::Edit::AddProperty {
                    task: &p.task,
                    name,
                }
            } else {
                flow_domain::Edit::AddParameter {
                    task: &p.task,
                    input: p.input,
                    name,
                }
            };
            if field.overflow || !p.writable(e) || !e.apply(crate::Drawing::Edit(edit)) {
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
        m.title = p.title(e.text());
        m.input = None;
        m.message = p.heading.clone();
        self.focus = p.focus();
    }
}
