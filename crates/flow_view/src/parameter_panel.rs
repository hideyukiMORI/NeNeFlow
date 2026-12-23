use crate::{action::Action, editor::Editor, list_cursor::ListCursor, tool::Tool};
use alloc::{
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec::Vec,
};
use flow_domain::ElementId;
use winsafe::co::VK;

#[cfg(test)]
mod tests;

pub(crate) struct ParameterPanel {
    pub(crate) sets: Option<crate::set_panel::SetPanel>,
    pub(crate) details: Option<crate::parameter_details::ParameterDetails>,
    pub(crate) links: Option<crate::association_panel::AssociationPanel>,
    pub(crate) task: ElementId,
    pub(crate) heading: String,
    pub(crate) input: bool,
    rows: [Vec<(String, String)>; 2],
    cursors: [ListCursor; 2],
    reason: [Option<&'static str>; 2],
}

impl ParameterPanel {
    const ACTIONS: [Action; 13] = [
        Action::Set(crate::set_action::SetAction::Sets),
        Action::IoDetails,
        Action::IoLinks,
        Action::IoTab(true),
        Action::IoTab(false),
        Action::ListRow(0),
        Action::ListRow(1),
        Action::ListRow(2),
        Action::ListPage(false),
        Action::ListPage(true),
        Action::Accept,
        Action::Dismiss,
        Action::IoLocate,
    ];

    pub(crate) fn replacing(&self) -> bool {
        self.links.as_ref().is_some_and(|l| l.replacing())
    }
    pub(crate) fn actions(&self) -> &'static [Action] {
        if let Some(s) = &self.sets {
            s.actions()
        } else if self.details.is_some() {
            &crate::parameter_details::ParameterDetails::ACTIONS
        } else if let Some(links) = &self.links {
            if links.located().is_some() {
                &Self::ACTIONS[3..]
            } else {
                &Self::ACTIONS[3..12]
            }
        } else {
            &Self::ACTIONS[..12]
        }
    }
    pub(crate) fn new(e: &Editor) -> Option<Self> {
        if !e.available(Tool::Parameters) {
            return None;
        }
        let task = if let Some(link) = e.data_link() {
            &link.task
        } else {
            e.node()?.id()
        };
        let p = &e.sheet.process;
        let t = e.text();
        let rows = [true, false].map(|input| Self::rows(e, task, input));
        let reason = [true, false].map(|input| {
            if e.sheet.read_only() || e.sheet.status != crate::FileStatus::Idle {
                Some(t.io_locked)
            } else if p.can_add_parameter(task, input) {
                None
            } else if p
                .task_io(task)
                .is_some_and(|spec| spec.sets(input).len() > 1)
            {
                Some(t.io_multiple)
            } else {
                Some(t.io_locked)
            }
        });
        Some(Self {
            sets: None,
            links: e
                .data_link()
                .map(|l| crate::association_panel::AssociationPanel::reconnect(e, l)),
            details: None,
            task: task.clone(),
            heading: format!("{}   ·   {}", task.as_str(), e.name()),
            input: true,
            cursors: [
                ListCursor::new(rows[0].len()),
                ListCursor::new(rows[1].len()),
            ],
            rows,
            reason,
        })
    }

    pub(crate) fn writable(&self, e: &Editor) -> bool {
        !e.sheet.read_only()
            && e.sheet.status == crate::FileStatus::Idle
            && e.selected.as_ref() == Some(&self.task)
    }
    pub(crate) fn item<'a>(&self, e: &'a Editor) -> Option<&'a flow_domain::IoParameter> {
        let spec = e.sheet.process.task_io(&self.task)?;
        let items = if self.input {
            spec.inputs()
        } else {
            spec.outputs()
        };
        items.get(self.cursors[usize::from(!self.input)].chosen)
    }
    pub(crate) fn prompt(&self) -> Option<crate::parameter_prompt::ParameterPrompt> {
        self.details.as_ref()?.prompt
    }
    fn rows(e: &Editor, task: &ElementId, input: bool) -> Vec<(String, String)> {
        let p = &e.sheet.process;
        let Some(spec) = p.task_io(task) else {
            return Vec::new();
        };
        let mut sets = BTreeMap::<_, Vec<_>>::new();
        for (i, set) in spec.sets(input).iter().enumerate() {
            for id in &set.members {
                sets.entry(id).or_default().push((i + 1).to_string());
            }
        }
        let mut counts = BTreeMap::<_, usize>::new();
        for slot in p.task_links(task).filter_map(|link| link.slot.as_ref()) {
            *counts.entry(slot).or_default() += 1;
        }
        let t = e.text();
        let items = if input { spec.inputs() } else { spec.outputs() };
        items
            .iter()
            .map(|item| {
                let id = &item.id;
                let name = item
                    .name
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or(t.io_unnamed);
                let count = counts.get(id).copied().unwrap_or(0);
                let members = sets.get(id).map(|list| list.join(", ")).unwrap_or_default();
                (
                    name.into(),
                    format!(
                        "ID  {}     ·     {} {}     ·     {} {}",
                        id.as_str(),
                        t.io_links,
                        count,
                        t.io_sets,
                        members
                    ),
                )
            })
            .collect()
    }

    pub(crate) fn cursor(&self) -> &ListCursor {
        if let Some(s) = &self.sets {
            return s.cursor();
        }
        if let Some(d) = &self.details {
            return &d.cursor;
        }
        if let Some(links) = &self.links {
            return links.cursor();
        }
        &self.cursors[usize::from(!self.input)]
    }
    pub(crate) fn cursor_mut(&mut self) -> &mut ListCursor {
        if let Some(s) = &mut self.sets {
            return s.cursor_mut();
        }
        if let Some(d) = &mut self.details {
            return &mut d.cursor;
        }
        if let Some(links) = &mut self.links {
            return links.cursor_mut();
        }
        &mut self.cursors[usize::from(!self.input)]
    }
    pub(crate) fn row(
        &self,
        row: usize,
        t: &crate::canvas_text::CanvasText,
    ) -> Option<(String, String)> {
        if let Some(s) = &self.sets {
            return s.row(row, t);
        }
        if let Some(d) = &self.details {
            return d.row(row, t);
        }
        if let Some(links) = &self.links {
            return links.row(row);
        }
        self.rows[usize::from(!self.input)]
            .get(self.cursor().start() + row)
            .cloned()
    }
    pub(crate) fn reason(&self) -> Option<&'static str> {
        if let Some(d) = &self.details {
            return d.reason;
        }
        if let Some(links) = &self.links {
            return links.reason;
        }
        self.reason[usize::from(!self.input)]
    }
    pub(crate) fn hint(&self, t: &crate::canvas_text::CanvasText) -> String {
        if let Some(s) = &self.sets {
            return s.hint(t);
        }
        if let Some(links) = &self.links {
            if let Some(reason) = links.reason {
                return format!("{}   ·   {}", reason, links.direction);
            }
            return links.direction.clone();
        }
        if let Some(reason) = self.reason() {
            return reason.into();
        }
        let status = if self.cursor().len() == 0 {
            t.io_empty.into()
        } else {
            format!("← →   {} / {}", t.io_input, t.io_output)
        };
        format!("{status}      ·      Insert   {}", t.io_add)
    }
    pub(crate) fn tab(&self, input: bool, t: &crate::canvas_text::CanvasText) -> String {
        if let Some(s) = &self.sets {
            return s.tab(input, t);
        }
        if let Some(links) = &self.links {
            return links.tab(input, t);
        }
        let label = if input { t.io_input } else { t.io_output };
        format!("{}   {}", label, self.cursors[usize::from(!input)].len())
    }
    pub(crate) fn heading(&self) -> &str {
        if let Some(s) = &self.sets {
            return &s.heading;
        }
        if let Some(d) = &self.details {
            return &d.heading;
        }
        self.links
            .as_ref()
            .map_or(&self.heading, |links| &links.heading)
    }
    pub(crate) fn left(&self) -> bool {
        if let Some(s) = &self.sets {
            return s.left();
        }
        self.links
            .as_ref()
            .map_or(self.input, |links| links.candidates)
    }
    pub(crate) fn select_tab(&mut self, left: bool) {
        if let Some(s) = &mut self.sets {
            return s.select_tab(left);
        }
        if let Some(links) = &mut self.links {
            links.candidates = left;
        } else {
            self.input = left;
        }
    }
    pub(crate) fn confirming(&self) -> bool {
        self.sets.as_ref().is_some_and(|s| s.prompt.is_some())
            || self.links.as_ref().is_some_and(|links| links.confirming)
    }
    pub(crate) fn focus(&self) -> Action {
        if let Some(s) = &self.sets
            && self.cursor().len() == 0
        {
            let b = crate::set_action::SetAction::Parameter;
            return if s.available(b) {
                Action::Set(b)
            } else {
                Action::Dismiss
            };
        }
        if self.cursor().len() == 0 && self.reason().is_none() {
            Action::Accept
        } else {
            self.cursor().focus()
        }
    }
    pub(crate) fn shortcut(&self, key: VK) -> Option<Action> {
        if let Some(s) = &self.sets {
            return s.shortcut(key);
        }
        if self.details.is_some() {
            return (key == VK::DELETE).then_some(Action::IoDelete);
        }
        if let Some(links) = &self.links {
            if links.replacing() {
                return None;
            }
            if key == VK::CHAR_G && links.located().is_some() {
                return Some(Action::IoLocate);
            }
            return (key == VK::DELETE && !self.left()).then_some(Action::Accept);
        }
        if key == VK::CHAR_S {
            return Some(Action::Set(crate::set_action::SetAction::Sets));
        }
        if key == VK::F2 {
            return Some(Action::IoDetails);
        }
        if key == VK::CHAR_L {
            return Some(Action::IoLinks);
        }
        (key == VK::INSERT).then_some(Action::Accept)
    }
    pub(crate) fn key(&mut self, key: VK) -> bool {
        if self.details.is_none() && (key == VK::LEFT || key == VK::RIGHT) {
            self.select_tab(key == VK::LEFT);
            return true;
        }
        self.cursor_mut().key(key)
    }
    pub(crate) fn submit_link(&mut self, e: &mut Editor) -> Option<String> {
        let links = self.links.as_mut()?;
        links.check(e);
        if links.reason.is_some() {
            links.confirming = false;
            return None;
        }
        if (links.replacing() || !links.candidates) && !links.confirming {
            let message = links.confirmation()?;
            links.confirming = true;
            return Some(message);
        }
        links.confirming = false;
        if e.apply(crate::Drawing::Edit(links.edit()?)) {
            self.refresh(e);
        } else {
            links.reason = Some(if e.notice.is_empty() {
                e.text().io_unavailable
            } else {
                e.notice
            });
        }
        None
    }
    pub(crate) fn refresh(&mut self, e: &Editor) {
        let Some(mut next) = Self::new(e) else { return };
        next.input = self.input;
        let other = usize::from(self.input);
        next.cursors[other].chosen = self.cursors[other].chosen;
        if self.links.is_some() || self.details.is_some() || self.sets.is_some() {
            let last = next.cursor().len().saturating_sub(1);
            next.cursor_mut().chosen = self.cursors[usize::from(!self.input)].chosen.min(last);
        } else {
            next.cursor_mut().key(VK::END);
        }
        *self = next;
    }
}
