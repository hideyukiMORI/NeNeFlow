use super::{Drawing, Editor, ElementId, Sheet, Tool};
use alloc::{boxed::Box, format, string::String};
use flow_domain::{CallKind, NodeKind, Process};

impl Editor {
    pub(crate) fn document(&self) -> &Process {
        self.root.as_ref().unwrap_or(&self.sheet.process)
    }
    pub(crate) fn target(&self) -> Option<&ElementId> {
        self.node()?.called_element()
    }
    pub(crate) fn call_label(&self) -> String {
        let Some(key) = self.target() else {
            return String::new();
        };
        let Some((_, _, name)) = self.document().call_targets().find(|(id, ..)| *id == key) else {
            return String::new();
        };
        format!("呼出先  {}  F3", name.unwrap_or(key.as_str()))
    }
    pub(crate) fn page_label(&self) -> &'static str {
        if self.called_page().is_some() {
            "呼出先を開く  F8"
        } else if self.root.is_some() {
            "呼出元に戻る  F8"
        } else {
            "図を選ぶ  F8"
        }
    }
    pub(crate) fn call_list(&self, tool: Tool) -> bool {
        tool == Tool::CallTarget
            || (tool == Tool::Canvas && self.tool == Tool::CALL)
            || (tool == Tool::CallPage && self.root.is_none() && self.called_page().is_none())
    }
    pub(crate) fn called_page(&self) -> Option<&ElementId> {
        let node = self.node()?;
        if node.kind() != NodeKind::CallActivity(CallKind::Process) {
            return None;
        }
        let key = node.called_element()?;
        self.document()
            .diagrams()
            .find(|p| p.id() == Some(key))?
            .id()
    }
    pub(super) fn can_assign_call(&self) -> bool {
        self.target().is_some()
            && !self.sheet.process.names_only()
            && self.sheet.status == crate::FileStatus::Idle
    }
    pub(super) fn page_available(&self) -> bool {
        self.sheet.status == crate::FileStatus::Idle
            && (self.called_page().is_some()
                || (self.selected.is_none() && self.document().diagrams().nth(1).is_some()))
    }
    pub(super) fn routed<'a>(
        &self,
        request: Drawing<'a>,
        page: Option<&'a ElementId>,
    ) -> Drawing<'a> {
        if let Some(id) = page
            && let Drawing::Edit(edit) = request
        {
            return Drawing::Edit(flow_domain::Edit::OnPage(id, Box::new(edit)));
        }
        request
    }

    pub(crate) fn present_sheet(&mut self, mut sheet: Sheet, reset: bool) {
        if !reset && self.root.is_some() {
            let viewed = sheet
                .process
                .diagrams()
                .skip(1)
                .find(|p| p.id() == self.sheet.process.id())
                .cloned();
            if let Some(page) = viewed {
                self.root = Some(sheet.process);
                sheet.process = page;
                self.sheet = sheet;
                return;
            }
        }
        self.trail.clear();
        self.root = None;
        self.sheet = sheet;
    }

    pub(crate) fn show_page(&mut self, id: &ElementId, size: (i32, i32)) {
        if let Some(owner) = self.sheet.process.id().cloned() {
            if self.trail.iter().any(|(seen, ..)| seen == id) {
                while let Some((prior, ..)) = self.trail.pop() {
                    if &prior == id {
                        break;
                    }
                }
            } else {
                self.trail.push((owner, self.selected.clone(), self.view));
            }
            self.switch_page(id, size);
        }
    }

    fn switch_page(&mut self, id: &ElementId, size: (i32, i32)) {
        let doc = self.document().clone();
        let Some(page) = doc.diagrams().find(|p| p.id() == Some(id)).cloned() else {
            return;
        };
        self.root = (doc.id() != Some(id)).then_some(doc);
        self.sheet.process = page;
        self.cancel();
        self.selected = None;
        self.view.fit(&self.sheet.process, size);
        self.cursor = (218, 240);
    }

    pub(super) fn back(&mut self, size: (i32, i32)) {
        if let Some((id, selection, view)) = self.trail.pop() {
            let key = self
                .document()
                .diagrams()
                .find(|p| p.id() == Some(&id))
                .and_then(Process::id)
                .or_else(|| self.document().id())
                .cloned();
            if let Some(key) = key {
                self.switch_page(&key, size);
                let grid = self.view.grid;
                self.view = view;
                self.view.grid = grid;
                if let Some(node) =
                    selection.filter(|n| self.sheet.process.nodes().iter().any(|p| p.id() == n))
                {
                    self.locate_shape(node, size);
                }
            }
        }
    }
    pub(super) fn visit(&mut self, size: (i32, i32)) {
        if let Some(id) = self.called_page().cloned() {
            self.show_page(&id, size);
        } else {
            self.back(size);
        }
    }
}
