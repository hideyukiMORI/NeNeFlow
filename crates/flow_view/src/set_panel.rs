use crate::{
    action::Action, canvas_text::CanvasText, editor::Editor, list_cursor::ListCursor,
    parameter_panel::ParameterPanel, set_action::SetAction as Button,
};
use alloc::{format, string::String};
use flow_domain::{ElementId, IoParameter, IoSet, IoSetTarget, IoSpecification};
use winsafe::co::VK;
mod display;
mod operations;

pub(crate) struct SetPanel {
    spec: IoSpecification,
    task: ElementId,
    input: bool,
    groups: [ListCursor; 2],
    inside: Option<bool>,
    contents: [ListCursor; 2],
    pub(crate) prompt: Option<Button>,
    pub(crate) heading: String,
    locked: bool,
}
impl SetPanel {
    const GROUPS: [Action; 12] = Button::actions(true);
    const CONTENTS: [Action; 12] = Button::actions(false);
    pub(crate) fn actions(&self) -> &'static [Action] {
        match self.inside {
            None => &Self::GROUPS,
            Some(true) => &Self::CONTENTS,
            Some(false) => &Self::CONTENTS[..9],
        }
    }
    pub(crate) fn new(p: &ParameterPanel, e: &Editor) -> Option<Self> {
        let diagram = &e.sheet.process;
        let spec = diagram.task_io(&p.task)?.clone();
        let groups = [true, false].map(|input| ListCursor::new(spec.sets(input).len()));
        Some(Self {
            spec,
            groups,
            task: p.task.clone(),
            input: p.input,
            inside: None,
            contents: [ListCursor::new(0), ListCursor::new(0)],
            prompt: None,
            heading: p.heading.clone(),
            locked: !p.writable(e) || !diagram.can_edit_io_sets(&p.task),
        })
    }
    pub(crate) fn left(&self) -> bool {
        self.inside.unwrap_or(self.input)
    }
    pub(crate) fn select_tab(&mut self, left: bool) {
        if self.inside.is_some() {
            self.inside = Some(left);
        } else {
            self.input = left;
        }
    }
    pub(crate) fn cursor(&self) -> &ListCursor {
        match self.inside {
            None => &self.groups[usize::from(!self.input)],
            Some(left) => &self.contents[usize::from(!left)],
        }
    }
    pub(crate) fn cursor_mut(&mut self) -> &mut ListCursor {
        match self.inside {
            None => &mut self.groups[usize::from(!self.input)],
            Some(left) => &mut self.contents[usize::from(!left)],
        }
    }
    fn target(&self) -> IoSetTarget<'_> {
        IoSetTarget {
            task: &self.task,
            input: self.input,
            index: self.groups[usize::from(!self.input)].chosen,
        }
    }
    fn set(&self) -> &IoSet {
        &self.spec.sets(self.input)[self.target().index]
    }
    fn items(&self) -> &[IoParameter] {
        if self.input {
            self.spec.inputs()
        } else {
            self.spec.outputs()
        }
    }
    fn item(&self) -> Option<&ElementId> {
        Some(&self.items().get(self.contents[0].chosen)?.id)
    }
    fn linked(&self, i: usize) -> bool {
        self.spec
            .sets(!self.input)
            .get(i)
            .and_then(|s| s.id.as_ref())
            .is_some_and(|id| self.set().counterparts.contains(id))
    }
    pub(crate) fn toggle(&self, b: Button) -> Option<bool> {
        let id = self.item()?;
        match b {
            Button::Optional => Some(self.set().optional.contains(id)),
            Button::During => Some(self.set().while_executing.contains(id)),
            Button::Sets | Button::Add | Button::Rename | Button::Delete | Button::Parameter => {
                None
            }
        }
    }
    pub(crate) fn available(&self, b: Button) -> bool {
        if self.locked {
            return false;
        }
        match b {
            Button::Sets => false,
            Button::Delete => self.spec.can_remove_set(self.input, self.target().index),
            Button::Optional | Button::During => self
                .item()
                .is_some_and(|id| self.set().members.contains(id)),
            Button::Rename | Button::Add | Button::Parameter => true,
        }
    }
    pub(crate) fn accept(&self) -> bool {
        match self.inside {
            None => true,
            Some(false) => !self.locked,
            Some(true) => {
                !self.locked
                    && self.item().is_some_and(|id| {
                        !self.set().members.contains(id)
                            || self.spec.can_detach(self.input, self.target().index, id)
                    })
            }
        }
    }
    pub(crate) fn shortcut(&self, key: VK) -> Option<Action> {
        let button = match self.inside {
            None if key == VK::F2 => Button::Rename,
            None if key == VK::DELETE => Button::Delete,
            None if key == VK::INSERT => Button::Add,
            Some(true) if key == VK::INSERT => Button::Parameter,
            Some(true) if key == VK::CHAR_O => Button::Optional,
            Some(true) if key == VK::CHAR_W => Button::During,
            None | Some(true) | Some(false) => return None,
        };
        Some(Action::Set(button))
    }
}
