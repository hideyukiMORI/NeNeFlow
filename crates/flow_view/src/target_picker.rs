use crate::{
    action::Action, call_picker::CallPicker, editor::Editor, list_cursor::ListCursor,
    message_picker::MessagePicker, modal::Modal,
};
use alloc::string::String;

pub(crate) enum TargetPicker {
    Item(crate::item_picker::ItemPicker),
    Event(crate::event_picker::EventPicker),
    Call(CallPicker),
    Message(MessagePicker),
}

impl TargetPicker {
    pub(crate) fn cursor(&self) -> &ListCursor {
        match self {
            Self::Call(p) => &p.cursor,
            Self::Item(p) => &p.cursor,
            Self::Event(p) => &p.cursor,
            Self::Message(p) => &p.cursor,
        }
    }
    pub(crate) fn cursor_mut(&mut self) -> &mut ListCursor {
        match self {
            Self::Call(p) => &mut p.cursor,
            Self::Item(p) => &mut p.cursor,
            Self::Event(p) => &mut p.cursor,
            Self::Message(p) => &mut p.cursor,
        }
    }
    pub(crate) fn confirming(&self) -> bool {
        match self {
            Self::Call(p) => p.confirming,
            Self::Item(p) => p.confirming,
            Self::Event(_) => false,
            Self::Message(p) => p.confirming,
        }
    }
    pub(crate) fn row(&self, row: usize) -> Option<(String, String)> {
        match self {
            Self::Call(p) => p.row(row),
            Self::Item(p) => p.row(row),
            Self::Event(p) => p.row(row),
            Self::Message(p) => p.row(row),
        }
    }
    fn accept(&mut self, m: &mut Modal, e: &mut Editor, size: (i32, i32)) -> Option<Action> {
        match self {
            Self::Call(p) => p.accept(m, e, size),
            Self::Item(p) => p.accept(m, e),
            Self::Event(p) => p.accept(e, size),
            Self::Message(p) => p.accept(m, e),
        }
    }
}
impl crate::controls::Controls {
    pub(crate) fn target_action(&mut self, action: Action) -> bool {
        if action == Action::Dismiss
            && let Some(m) = self.modal.as_mut()
            && let Some(TargetPicker::Item(mut item)) =
                m.targets.take_if(|p| matches!(p, TargetPicker::Item(_)))
        {
            let focus = item.back(m);
            m.targets = Some(TargetPicker::Item(item));
            if let Some(action) = focus {
                self.focus = action;
                return true;
            }
        }
        if action != Action::Accept || self.modal.as_ref().is_none_or(|m| m.targets.is_none()) {
            return false;
        }
        let Some(mut m) = self.modal.take() else {
            return false;
        };
        let Some(mut picker) = m.targets.take() else {
            return false;
        };
        let size = (self.width, self.height);
        if let Some(e) = self.drawing()
            && let Some(focus) = picker.accept(&mut m, e, size)
        {
            m.targets = Some(picker);
            self.modal = Some(m);
            self.focus = focus;
        } else {
            self.focus = Action::Draw(crate::tool::Tool::Canvas);
        }
        true
    }
}
