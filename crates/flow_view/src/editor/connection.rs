use super::{Drawing, Edit, Editor, ElementId, FlowNode, Gesture, Tool};

impl Editor {
    pub(crate) fn connection_handles(&self) -> Option<[(f32, f32); 4]> {
        if !self.available(Tool::Connect) || self.tool != Tool::Select {
            return None;
        }
        let node = self.node().filter(|n| n.kind().can_start_connection())?;
        self.view.handles(node.bounds()?)
    }
    pub(super) fn handle_at(&self, point: (i32, i32)) -> Option<ElementId> {
        let ports = self.connection_handles()?;
        self.selected
            .as_ref()
            .filter(|_| {
                ports.iter().any(|(x, y)| {
                    (point.0 as f32 - x).abs() <= 5. && (point.1 as f32 - y).abs() <= 5.
                })
            })
            .cloned()
    }
    pub(crate) fn connection_source(&self) -> Option<&ElementId> {
        self.source.as_ref().or_else(|| {
            self.drag
                .as_ref()
                .filter(|d| d.connect && d.moved())?
                .target
                .as_ref()
        })
    }
    pub(crate) fn connection_target(&self) -> Option<&FlowNode> {
        let source = self.connection_source()?;
        self.node_at(self.cursor).filter(|n| n.id() != source)
    }
    pub(super) fn drag_hint(&self) -> &'static str {
        let Some(from) = self.connection_source() else {
            return self.text().drag_source;
        };
        if let Some(node) = self.connection_target()
            && self
                .sheet
                .process
                .connection_layout(from, node.id())
                .is_err()
        {
            return self.text().invalid_link;
        }
        self.text().drop_target
    }
    pub(super) fn drop_connection(&mut self, drag: Gesture) {
        let Some(from) = drag.target else {
            self.notice = self.text().drag_source;
            return;
        };
        let Some(node) = self.node_at(drag.last) else {
            self.notice = self.text().link_canceled;
            return;
        };
        let to = node.id().clone();
        if from == to {
            self.notice = self.text().self_loop;
            return;
        }
        self.connect_nodes(&from, &to);
    }
    pub(super) fn connect_nodes(&mut self, from: &ElementId, to: &ElementId) {
        if self.apply(Drawing::Edit(Edit::Connect { from, to })) {
            self.selected = self
                .sheet
                .process
                .flows()
                .iter()
                .rfind(|f| f.source() == from && f.target() == to)
                .map(|f| f.id().clone());
        }
    }
}

#[cfg(test)]
mod tests;
