use super::{Action, Button, Editor, ListCursor, SetPanel, format};
use crate::{input::Input, modal::Modal};
use flow_domain::{Edit, IoSetChange as Change};

impl SetPanel {
    pub(crate) fn act(&mut self, m: &mut Modal, e: &mut Editor, action: Action) -> bool {
        if let Some(button) = self.prompt.take() {
            if action == Action::Accept {
                self.commit(e, Action::Set(button), m.value());
            }
            m.input = None;
        } else if action == Action::Dismiss {
            if self.inside.take().is_none() {
                return false;
            }
            self.heading = self.task.as_str().into();
        } else if action == Action::Accept && self.inside.is_none() {
            self.inside = Some(true);
            self.contents = [
                ListCursor::new(self.items().len()),
                ListCursor::new(self.spec.sets(!self.input).len()),
            ];
            self.heading = self.title(e.text());
        } else if let Action::IoTab(left) = action {
            self.select_tab(left);
        } else if let Action::Set(
            button @ (Button::Add | Button::Rename | Button::Delete | Button::Parameter),
        ) = action
        {
            self.open(m, e, button);
            return true;
        } else if matches!(
            action,
            Action::Accept | Action::Set(Button::Optional | Button::During)
        ) {
            self.commit(e, action, None);
        } else {
            self.cursor_mut().select(action);
        }
        m.title = e.text().io_group;
        m.message = self.heading.clone();
        true
    }

    fn open(&mut self, m: &mut Modal, e: &Editor, b: Button) {
        let t = e.text();
        self.prompt = Some(b);
        m.message = self.title(t);
        m.title = match b {
            Button::Delete => t.io_remove_set,
            Button::Parameter => t.io_items,
            Button::Rename => t.store_rename,
            Button::Add | Button::Optional | Button::During | Button::Sets => t.io_group,
        };
        if b == Button::Delete {
            let id = self.set().id.as_ref().map_or(t.unset, |id| id.as_str());
            m.message = format!(
                "{}\nID {id}   ·   {} {}",
                m.message,
                t.io_items,
                self.set().members.len()
            );
        } else {
            let name = if b == Button::Rename {
                self.set().name.clone()
            } else {
                None
            };
            if b == Button::Add {
                m.message = format!(
                    "{}   ·   {}",
                    self.task.as_str(),
                    if self.input { t.io_input } else { t.io_output }
                );
            }
            m.input = Some(Input::new(name.unwrap_or_default()));
        }
    }

    fn change<'a>(&'a self, action: Action, text: Option<&'a str>) -> Option<Change<'a>> {
        let name = text.filter(|s| !s.trim().is_empty());
        if let Action::Set(button) = action {
            return match button {
                Button::Add => Some(Change::Add(name)),
                Button::Rename if text == self.set().name.as_deref() => Some(Change::Rename(text)),
                Button::Rename => Some(Change::Rename(name)),
                Button::Delete => Some(Change::Remove),
                Button::Parameter => Some(Change::Parameter(name)),
                Button::Optional => Some(Change::Optional(self.item()?, !self.toggle(button)?)),
                Button::During => Some(Change::WhileExecuting(self.item()?, !self.toggle(button)?)),
                Button::Sets => None,
            };
        }
        if action != Action::Accept {
            return None;
        }
        match self.inside {
            None => None,
            Some(true) => Some(Change::Member(
                self.item()?,
                !self.set().members.contains(self.item()?),
            )),
            Some(false) => {
                let i = self.cursor().chosen;
                Some(Change::Counterpart(i, !self.linked(i)))
            }
        }
    }

    fn commit(&mut self, e: &mut Editor, action: Action, text: Option<&str>) {
        let Some(change) = self.change(action, text) else {
            return;
        };
        if self.locked
            || e.sheet.read_only()
            || e.sheet.status != crate::FileStatus::Idle
            || e.selected.as_ref() != Some(&self.task)
            || e.sheet.process.task_io(&self.task) != Some(&self.spec)
            || !e.apply(crate::Drawing::Edit(Edit::ChangeIoSet(
                self.target(),
                change,
            )))
        {
            self.locked = true;
            return;
        }
        let Some(spec) = e.sheet.process.task_io(&self.task) else {
            return;
        };
        self.spec = spec.clone();
        if matches!(action, Action::Set(Button::Delete | Button::Add)) {
            let len = self.spec.sets(self.input).len();
            let index = if action == Action::Set(Button::Add) {
                len - 1
            } else {
                self.target().index.min(len - 1)
            };
            let cursor = self.cursor_mut();
            *cursor = ListCursor::new(len);
            cursor.chosen = index;
        } else if action == Action::Set(Button::Parameter) {
            let len = self.items().len();
            self.contents[0] = ListCursor::new(len);
            self.contents[0].chosen = len - 1;
        }
    }
}
