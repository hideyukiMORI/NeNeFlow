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
    pub(crate) task: ElementId,
    pub(crate) heading: String,
    pub(crate) input: bool,
    rows: [Vec<(String, String)>; 2],
    cursors: [ListCursor; 2],
    reason: [Option<&'static str>; 2],
}

impl ParameterPanel {
    pub(crate) const ACTIONS: [Action; 9] = [
        Action::IoTab(true),
        Action::IoTab(false),
        Action::ListRow(0),
        Action::ListRow(1),
        Action::ListRow(2),
        Action::ListPage(false),
        Action::ListPage(true),
        Action::Accept,
        Action::Dismiss,
    ];

    pub(crate) fn new(e: &Editor) -> Option<Self> {
        if !e.available(Tool::Parameters) {
            return None;
        }
        let task = e.node()?.id();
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
        &self.cursors[usize::from(!self.input)]
    }
    pub(crate) fn cursor_mut(&mut self) -> &mut ListCursor {
        &mut self.cursors[usize::from(!self.input)]
    }
    pub(crate) fn row(&self, row: usize) -> Option<(String, String)> {
        self.rows[usize::from(!self.input)]
            .get(self.cursor().start() + row)
            .cloned()
    }
    pub(crate) fn reason(&self) -> Option<&'static str> {
        self.reason[usize::from(!self.input)]
    }
    pub(crate) fn hint(&self, t: &crate::canvas_text::CanvasText) -> String {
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
        let label = if input { t.io_input } else { t.io_output };
        format!("{}   {}", label, self.cursors[usize::from(!input)].len())
    }
    pub(crate) fn focus(&self) -> Action {
        if self.cursor().len() == 0 && self.reason().is_none() {
            Action::Accept
        } else {
            self.cursor().focus()
        }
    }
    pub(crate) fn key(&mut self, key: VK) -> bool {
        if key == VK::LEFT || key == VK::RIGHT {
            self.input = key == VK::LEFT;
            return true;
        }
        self.cursor_mut().key(key)
    }
    pub(crate) fn refresh(&mut self, e: &Editor) {
        let Some(mut next) = Self::new(e) else { return };
        next.input = self.input;
        let other = usize::from(self.input);
        next.cursors[other].chosen = self.cursors[other].chosen;
        next.cursor_mut().key(VK::END);
        *self = next;
    }
}
