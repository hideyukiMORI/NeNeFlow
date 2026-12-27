use crate::{action::Action, editor::Editor, list_cursor::ListCursor, modal::Modal, tool::Tool};
use alloc::{format, string::String};
use flow_domain::{
    BoundaryChange as B, BoundaryEvent, Edit, ElementId, IntermediateEvent as I, NodeKind,
};

const EVENTS: [(NodeKind, &str); 4] = [
    (NodeKind::MessageStart, "一重丸・白い封筒　受信して開始"),
    (
        NodeKind::Intermediate(I::MessageCatch),
        "二重丸・白い封筒　途中で受信　E",
    ),
    (
        NodeKind::Intermediate(I::MessageThrow),
        "二重丸・塗りつぶした封筒　送出して続行",
    ),
    (
        NodeKind::MessageEnd,
        "太い丸・塗りつぶした封筒　送出して終了",
    ),
];

pub(crate) struct EventPicker {
    pub(crate) cursor: ListCursor,
    selected: Option<ElementId>,
    current: Option<bool>,
    text: &'static crate::canvas_text::CanvasText,
}
impl EventPicker {
    pub(crate) fn modal(e: &Editor, previous: Action) -> Modal {
        let selected = e.node().filter(|n| {
            e.sheet.process.can_attach_message(n)
                || n.kind() == NodeKind::Boundary(BoundaryEvent::Message)
        });
        let current = selected
            .and_then(|n| n.attachment())
            .map(flow_domain::Attachment::interrupts);
        let start = e.document().can_start_communication();
        let extra = if selected.is_some() {
            2
        } else {
            usize::from(start)
        };
        let mut cursor = ListCursor::new(EVENTS.len() + extra);
        cursor.chosen = EVENTS
            .iter()
            .position(|(k, _)| Tool::Place(*k) == e.tool)
            .unwrap_or(0);
        let title = if start {
            "メッセージイベントと通信図"
        } else {
            "メッセージイベント"
        };
        let mut m = Modal::edit(Tool::Events, title, String::new(), previous);
        m.input = None;
        m.message = if let Some(node) = selected {
            cursor.chosen = EVENTS.len() + usize::from(current == Some(false));
            let action = if current.is_some() {
                "割込を変更"
            } else {
                "境界を追加"
            };
            format!("{action}　{}", node.name().unwrap_or(node.id().as_str()))
        } else {
            if start {
                "イベントを配置、または次のページで通信図を作成"
            } else {
                "種類を選んで配置"
            }
            .into()
        };
        m.targets = Some(crate::target_picker::TargetPicker::Event(Self {
            cursor,
            selected: selected.map(|n| n.id().clone()),
            current,
            text: e.text(),
        }));
        m
    }
    pub(crate) fn row(&self, row: usize) -> Option<(String, String)> {
        let index = self.cursor.start() + row;
        if self.selected.is_none() && index == EVENTS.len() && index < self.cursor.len() {
            return Some((
                "内部プールの通信図を作成".into(),
                "依頼元と受付先をメッセージフローで接続".into(),
            ));
        }
        if self.selected.is_some() && (EVENTS.len()..self.cursor.len()).contains(&index) {
            let interrupt = index == EVENTS.len();
            let mark = if self.current == Some(interrupt) {
                "✓  "
            } else {
                ""
            };
            let (label, hint) = if interrupt {
                ("割込", "実線の二重丸　受信時に活動を中断")
            } else {
                ("非割込", "破線の二重丸　受信後も活動を続行")
            };
            return Some((format!("{mark}境界受信・{label}"), hint.into()));
        }
        let (kind, hint) = EVENTS.get(index)?;
        Some((
            crate::tool::kind_label(*kind, self.text).into(),
            (*hint).into(),
        ))
    }
    pub(crate) fn accept(&self, e: &mut Editor, size: (i32, i32)) -> Option<Action> {
        if self.selected.is_none() && self.cursor.chosen == EVENTS.len() {
            if self.cursor.chosen < self.cursor.len()
                && e.available(Tool::Events)
                && e.document().can_start_communication()
            {
                e.place_and_select(Edit::StartCommunication);
                e.activate(Tool::Fit, size, None);
            }
            return None;
        }
        if self.cursor.chosen >= EVENTS.len() {
            let id = self.selected.as_ref()?;
            if e.node()?.id() != id || !e.available(Tool::Events) {
                return None;
            }
            let interrupt = self.cursor.chosen == EVENTS.len();
            if self.current.is_some() {
                e.apply(crate::Drawing::Edit(Edit::Boundary(B::SetInterrupting {
                    id,
                    interrupt,
                })));
            } else {
                e.place_and_select(Edit::Boundary(B::AttachMessage {
                    activity: id,
                    interrupt,
                }));
            }
            return None;
        }
        let (kind, _) = EVENTS.get(self.cursor.chosen)?;
        let tool = Tool::Place(*kind);
        if e.available(tool) {
            e.activate(tool, size, None);
        }
        None
    }
}

#[cfg(test)]
mod tests;
