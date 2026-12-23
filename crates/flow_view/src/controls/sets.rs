use super::Controls;
use crate::{action::Action, modal::Modal, set_panel::SetPanel};

impl Controls {
    pub(super) fn set_available(&self, b: crate::set_action::SetAction) -> bool {
        let Some(p) = self.panel() else { return false };
        if let Some(s) = &p.sets {
            return s.available(b);
        }
        b == crate::set_action::SetAction::Sets
            && self
                .editor
                .as_ref()
                .is_some_and(|e| e.sheet.process.task_io(&p.task).is_some())
    }
    pub(super) fn set_action(&mut self, m: &mut Modal, action: Action) {
        let Some(mut p) = m.parameters.take() else {
            return;
        };
        if let Some(e) = self.drawing() {
            if let Some(sets) = p.sets.as_mut() {
                if !sets.act(m, e, action) {
                    p.refresh(e);
                    m.title = e.text().io;
                    m.message = p.heading.clone();
                }
            } else {
                p.sets = SetPanel::new(&p, e);
                m.title = e.text().io_group;
            }
        }
        self.focus = if m.input.is_some() {
            Action::Field
        } else if p.confirming() {
            Action::Dismiss
        } else {
            p.focus()
        };
        m.parameters = Some(p);
    }
}
