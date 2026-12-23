use crate::{action::Action, editor::Editor, list_cursor::ListCursor, modal::Modal, tool::Tool};
use alloc::{format, string::String, vec::Vec};
use flow_domain::{CallKind as Kind, CallTarget, Edit, ElementId};

#[cfg(test)]
mod tests;

pub(crate) fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Process => "プロセス",
        Kind::UserTask => "共通ユーザータスク",
        Kind::Task => "共通タスク",
        Kind::Unspecified => "未設定",
    }
}

pub(crate) struct CallPicker {
    pub(crate) cursor: ListCursor,
    pub(crate) confirming: bool,
    choices: Vec<(Option<ElementId>, Kind, String)>,
    current: Option<ElementId>,
}

impl CallPicker {
    pub(crate) fn modal(e: &Editor, tool: Tool, previous: Action) -> Modal {
        let mut choices = Vec::new();
        let doc = e.document();
        let view = tool == Tool::CallPage;
        if !view {
            for k in [Kind::Process, Kind::Task, Kind::UserTask] {
                if k != Kind::Process || doc.can_add_process() {
                    choices.push((None, k, String::new()));
                }
            }
        }
        for (id, k, name) in doc.call_targets() {
            if Some(id) != e.sheet.process.id() && (!view || k == Kind::Process) {
                choices.push((Some(id.clone()), k, name.unwrap_or("").into()));
            }
        }
        let current = if tool == Tool::CallTarget {
            e.target().cloned()
        } else {
            None
        };
        let mut cursor = ListCursor::new(choices.len());
        if current.is_some()
            && let Some(index) = choices.iter().position(|(id, ..)| id == &current)
        {
            cursor.chosen = index;
        }
        let title = if view {
            "図を開く"
        } else {
            "呼出先を選択"
        };
        let mut modal = Modal::edit(tool, title, String::new(), previous);
        modal.input = None;
        if current.is_some() {
            modal.message = format!("工程名　{}", e.name());
        }
        modal.calls = Some(Self {
            cursor,
            choices,
            confirming: false,
            current,
        });
        modal
    }

    pub(crate) fn row(&self, row: usize) -> Option<(String, String)> {
        let (id, kind, name) = self.choices.get(self.cursor.start() + row)?;
        let label = kind_name(*kind);
        if let Some(key) = id {
            let mark = if self.current.as_ref() == Some(key) {
                "✓ "
            } else {
                ""
            };
            return Some((
                format!("{mark}{name}"),
                format!("{label}   {}", key.as_str()),
            ));
        }
        Some((format!("＋  新しい{label}"), "作成して割り当てる".into()))
    }

    pub(crate) fn accept(
        &mut self,
        m: &mut Modal,
        e: &mut Editor,
        size: (i32, i32),
    ) -> Option<Action> {
        let (id, kind, name) = self.choices.get(self.cursor.chosen)?;
        if m.tool == Some(Tool::CallPage) {
            e.show_page(id.as_ref()?, size);
            return None;
        }
        if id.is_none() && m.input.is_none() && !self.confirming {
            m.title = "呼出先の名前";
            m.message = format!("新しい{}を作成", kind_name(*kind));
            m.input = Some(crate::input::Input::new(String::new()));
            return Some(Action::Field);
        }
        let input = m.value().or(m.result.as_deref()).unwrap_or("").trim();
        if id.is_none() && input.is_empty() {
            m.message = "呼出先の名前を入力してください".into();
            return Some(Action::Field);
        }
        if let Some(old) = &self.current
            && !self.confirming
        {
            if id.as_ref() == Some(old) {
                return None;
            }
            let to = id.as_ref().map_or_else(
                || format!("新規  {input}"),
                |key| format!("{name} [{}]", key.as_str()),
            );
            m.title = "呼出先を変更";
            m.message = format!("{}  →  {}  {to}", old.as_str(), kind_name(*kind));
            m.result = m.input.take().map(|i| i.text);
            self.confirming = true;
            return Some(Action::Accept);
        }
        let target = if let Some(key) = id {
            CallTarget::Existing(key)
        } else {
            CallTarget::Create(*kind, input)
        };
        e.apply_call(target, self.current.as_ref());
        None
    }
}

impl Editor {
    fn apply_call(&mut self, target: CallTarget<'_>, current: Option<&ElementId>) {
        if let Some(key) = current {
            if self.target() == Some(key)
                && let Some(id) = self.selected.clone()
            {
                self.apply(crate::Drawing::Edit(Edit::AssignCall { id: &id, target }));
            }
        } else if self.tool == Tool::CALL {
            let (x, y) = self.placement_center();
            let Ok(b) =
                flow_domain::NodeKind::CallActivity(Kind::Unspecified).initial_bounds(0., 0.)
            else {
                return;
            };
            self.place_and_select(Edit::PlaceCall {
                target,
                x: x - b.width() / 2.,
                y: y - b.height() / 2.,
            });
        }
    }
}

impl crate::controls::Controls {
    pub(crate) fn call_action(&mut self, action: Action) -> bool {
        if action != Action::Accept || self.modal.as_ref().is_none_or(|m| m.calls.is_none()) {
            return false;
        }
        let Some(mut m) = self.modal.take() else {
            return false;
        };
        let Some(mut picker) = m.calls.take() else {
            return false;
        };
        let size = (self.width, self.height);
        if let Some(e) = self.drawing()
            && let Some(focus) = picker.accept(&mut m, e, size)
        {
            m.calls = Some(picker);
            self.modal = Some(m);
            self.focus = focus;
        } else {
            self.focus = Action::Draw(Tool::Canvas);
        }
        true
    }
}
