use crate::{
    Drawing, action::Action, editor::Editor, list_cursor::ListCursor, modal::Modal, tool::Tool,
};
use alloc::{format, string::String, vec, vec::Vec};
use flow_domain::{Edit, ElementId, MessageTarget as Target};
mod choice;
#[cfg(test)]
mod tests;
use choice::Choice;

pub(crate) struct MessagePicker {
    pub(crate) cursor: ListCursor,
    pub(crate) confirming: bool,
    node: ElementId,
    current: Option<ElementId>,
    choices: Vec<Choice>,
}

impl MessagePicker {
    pub(crate) fn modal(e: &Editor, previous: Action) -> Option<Modal> {
        let event = e.node().filter(|n| n.kind().is_message_event())?;
        let usage = e.document().message_usage();
        let mut choices = vec![Choice::Create, Choice::Clear];
        let current = event.message_ref().cloned();
        let mut chosen = 0;
        let mut removable = Vec::new();
        for (key, name) in e.document().messages() {
            let count = usage.get(key).copied().unwrap_or(0);
            if current.as_ref() == Some(key) {
                chosen = choices.len();
            }
            let text = name.unwrap_or(e.text().unset);
            choices.push(Choice::Assign(key.clone(), text.into(), count));
            if count == 0 {
                removable.push(Choice::Remove(key.clone(), text.into()));
            }
        }
        choices.extend(removable);
        let mut cursor = ListCursor::new(choices.len());
        cursor.chosen = chosen;
        let mut m = Modal::edit(Tool::Message, "メッセージの割当", String::new(), previous);
        m.input = None;
        m.message = if let Some(a) = event.attachment() {
            let name = e
                .sheet
                .process
                .nodes()
                .iter()
                .find(|n| n.id() == &a.activity)
                .and_then(|n| n.name())
                .unwrap_or(a.activity.as_str());
            format!("{}　{name}　{}", e.message_role(), e.name())
        } else {
            format!(
                "{}　{}",
                crate::tool::kind_label(event.kind(), e.text()),
                e.name()
            )
        };
        m.targets = Some(crate::target_picker::TargetPicker::Message(Self {
            cursor,
            confirming: false,
            node: event.id().clone(),
            current,
            choices,
        }));
        Some(m)
    }

    pub(crate) fn row(&self, row: usize) -> Option<(String, String)> {
        let mark = |selected| if selected { "✓  " } else { "" };
        Some(match self.choices.get(self.cursor.start() + row)? {
            Choice::Create => (
                "＋  新しいメッセージ".into(),
                "宣言してこのイベントに割り当てる".into(),
            ),
            Choice::Clear => (
                format!("{}未設定", mark(self.current.is_none())),
                "このイベントの参照だけを外す".into(),
            ),
            Choice::Assign(id, name, count) => (
                format!("{}{name}", mark(self.current.as_ref() == Some(id))),
                format!("{}   ·   参照 {} 件", id.as_str(), count),
            ),
            Choice::Remove(id, name) => (
                format!("未使用の宣言を削除　{name}"),
                format!("{}   ·   参照なし", id.as_str()),
            ),
        })
    }

    pub(crate) fn accept(&mut self, m: &mut Modal, e: &mut Editor) -> Option<Action> {
        let choice = self.choices.get(self.cursor.chosen)?;
        if e.node()?.id() != &self.node {
            return None;
        }
        if matches!(choice, Choice::Create) && !self.confirming && m.input.is_none() {
            m.title = "新しいメッセージの名前";
            m.message = "このイベントに割り当てます".into();
            m.input = Some(crate::input::Input::new(String::new()));
            return Some(Action::Field);
        }
        if m.value().is_some_and(|s| s.trim().is_empty()) {
            m.message = "名前を入力してください".into();
            return Some(Action::Field);
        }
        if !self.confirming {
            match choice {
                Choice::Remove(id, name) => {
                    m.title = "未使用の宣言を削除";
                    m.message = format!("{name} [{}]　参照なし", id.as_str());
                    self.confirming = true;
                    return Some(Action::Dismiss);
                }
                Choice::Assign(key, ..) if Some(key) == self.current.as_ref() => return None,
                Choice::Clear if self.current.is_none() => return None,
                Choice::Assign(..) | Choice::Create | Choice::Clear => {}
            }
            if let Some(old) = &self.current {
                m.title = "このイベントだけ変更";
                let label = if let Choice::Assign(key, name, _) = choice {
                    format!("{name} [{}]", key.as_str())
                } else {
                    m.value().unwrap_or("未設定").into()
                };
                m.message = format!("{} → {label}　他の参照は維持", old.as_str());
                m.result = m.input.take().map(|i| i.text);
                self.confirming = true;
                return Some(Action::Dismiss);
            }
        }
        let target = match choice {
            Choice::Create => Target::Create(m.value().or(m.result.as_deref())?.trim()),
            Choice::Assign(id, ..) => Target::Existing(id),
            Choice::Clear => Target::Clear,
            Choice::Remove(id, ..) => {
                e.apply(Drawing::Edit(Edit::RemoveMessage(id)));
                return None;
            }
        };
        e.apply(Drawing::Edit(Edit::SetMessage {
            node: &self.node,
            target,
        }));
        None
    }
}

impl Editor {
    pub(crate) fn can_assign_message(&self) -> bool {
        self.message_event_selected()
            && self.sheet.status == crate::FileStatus::Idle
            && !self.sheet.process.names_only()
    }
    pub(crate) fn message_event_selected(&self) -> bool {
        self.node().is_some_and(|n| n.kind().is_message_event())
    }
    pub(crate) fn message_label(&self) -> String {
        let key = self.node().and_then(flow_domain::FlowNode::message_ref);
        let label = key.map_or(self.text().unset, |id| {
            self.document()
                .messages()
                .find(|(k, _)| *k == id)
                .and_then(|(_, n)| n)
                .unwrap_or(id.as_str())
        });
        format!("{}  {label}  F3", self.message_role())
    }
    fn message_role(&self) -> &'static str {
        if let Some(a) = self.node().and_then(flow_domain::FlowNode::attachment) {
            return if a.interrupts() {
                "割込受信"
            } else {
                "非割込受信"
            };
        }
        if self.node().is_some_and(|n| {
            n.kind().message_direction() == Some(flow_domain::MessageDirection::Send)
        }) {
            "送出"
        } else {
            "受信"
        }
    }
}
