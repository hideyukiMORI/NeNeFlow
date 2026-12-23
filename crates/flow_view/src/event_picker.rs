use crate::{action::Action, editor::Editor, list_cursor::ListCursor, modal::Modal, tool::Tool};
use alloc::string::String;
use flow_domain::{IntermediateEvent as I, NodeKind};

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
    text: &'static crate::canvas_text::CanvasText,
}
impl EventPicker {
    pub(crate) fn modal(e: &Editor, previous: Action) -> Modal {
        let mut cursor = ListCursor::new(EVENTS.len());
        cursor.chosen = EVENTS
            .iter()
            .position(|(k, _)| Tool::Place(*k) == e.tool)
            .unwrap_or(0);
        let mut m = Modal::edit(Tool::Events, "メッセージイベント", String::new(), previous);
        m.input = None;
        m.message = "種類を選んで配置".into();
        m.targets = Some(crate::target_picker::TargetPicker::Event(Self {
            cursor,
            text: e.text(),
        }));
        m
    }
    pub(crate) fn row(&self, row: usize) -> Option<(String, String)> {
        let (kind, hint) = EVENTS.get(self.cursor.start() + row)?;
        Some((
            crate::tool::kind_label(*kind, self.text).into(),
            (*hint).into(),
        ))
    }
    pub(crate) fn accept(&self, e: &mut Editor, size: (i32, i32)) -> Option<Action> {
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
