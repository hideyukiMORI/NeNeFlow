use super::{Editor, NodeKind, Tool};
use winsafe::co::VK;

impl Editor {
    fn cycle_id(&self, tool: Tool) -> Option<flow_domain::ElementId> {
        let p = &self.sheet.process;
        let candidates = self.note_sources();
        let ids = p
            .visible_nodes()
            .filter(|n| candidates.as_ref().is_none_or(|ids| ids.contains(n.id())))
            .map(|n| n.id())
            .chain(
                p.visible_flows()
                    .filter(|_| !matches!(self.tool, Tool::Connect | Tool::Associate))
                    .map(|f| f.id()),
            );
        let ids = ids.chain(
            self.sheet
                .process
                .data_shapes()
                .filter(|_| !matches!(self.tool, Tool::Connect | Tool::Associate))
                .map(|d| d.id()),
        );
        let ids = ids.chain(
            p.visible_data_links()
                .filter(|_| !matches!(self.tool, Tool::Connect | Tool::Associate))
                .map(|l| &l.id),
        );
        let ids = ids.chain(
            p.visible_artifacts()
                .filter(|a| {
                    !matches!(self.tool, Tool::Connect | Tool::Associate)
                        && !matches!(a, flow_domain::Artifact::Group { .. })
                })
                .map(|a| a.id()),
        );
        let mut ids = ids.chain(
            p.lanes()
                .iter()
                .filter(|_| !matches!(self.tool, Tool::Connect | Tool::Associate))
                .map(|l| l.id()),
        );
        let count = ids.clone().count();
        if count == 0 {
            return None;
        }
        let current = ids
            .clone()
            .position(|id| Some(id) == self.selected.as_ref());
        let next = if tool == Tool::Previous {
            (current.unwrap_or(0) + count - 1) % count
        } else {
            current.map_or(0, |i| (i + 1) % count)
        };
        ids.nth(next).cloned()
    }
    pub(super) fn cycle(&mut self, tool: Tool, size: (i32, i32)) {
        let Some(id) = self.cycle_id(tool) else {
            return;
        };
        if self.sheet.process.data_link(&id).is_some() {
            self.locate_link(id, size);
            return;
        }
        self.locate_shape(id, size);
    }
    pub(super) fn locate_shape(&mut self, id: flow_domain::ElementId, size: (i32, i32)) {
        self.selected = Some(id);
        if let Some(b) = self
            .node()
            .and_then(|n| n.bounds())
            .or_else(|| self.data_reference()?.bounds())
            .or_else(|| self.note_bounds())
            .or_else(|| self.lane().map(|l| l.bounds()))
        {
            let ((x, y), (r, bottom)) = self.view.area(b);
            let (cx, cy) = (((x + r) / 2.) as i32, ((y + bottom) / 2.) as i32);
            let [l, t, w, h] = Tool::Canvas.bounds(size.0, size.1);
            self.cursor = (cx.clamp(l + 16, l + w - 16), cy.clamp(t + 16, t + h - 16));
            self.view.pan((self.cursor.0 - cx, self.cursor.1 - cy));
        }
    }
    pub(crate) fn key(&mut self, key: VK, size: (i32, i32)) -> Option<Tool> {
        if self.sheet.status == crate::FileStatus::Opening {
            return None;
        }
        if key == VK::ESCAPE {
            if self.root.is_some() && self.tool == Tool::Select && self.drag.is_none() {
                self.back(size);
                return None;
            }
            self.cancel();
            self.selected = None;
            return None;
        }
        let ctrl = winsafe::GetKeyState(VK::CONTROL).0;
        if let Some((_, dx, dy)) = [
            (VK::LEFT, -1, 0),
            (VK::RIGHT, 1, 0),
            (VK::UP, 0, -1),
            (VK::DOWN, 0, 1),
        ]
        .into_iter()
        .find(|(code, ..)| *code == key)
        {
            self.arrows((dx, dy), ctrl, size);
            return None;
        }
        if ctrl {
            if key == VK::CHAR_S && winsafe::GetKeyState(VK::SHIFT).0 {
                return Some(Tool::SaveAs);
            }
            return [
                (VK::CHAR_O, Tool::Open),
                (VK::CHAR_P, Tool::Print),
                (VK::CHAR_S, Tool::Save),
                (VK::CHAR_N, Tool::New),
                (VK::CHAR_Z, Tool::Undo),
                (VK::CHAR_Y, Tool::Redo),
            ]
            .into_iter()
            .find(|(code, _)| *code == key)
            .map(|(_, t)| t);
        }
        if self.editable_link() && [VK::INSERT, VK::DELETE, VK::END].contains(&key) {
            self.bend_key(Some(key), (0, 0));
            return None;
        }
        self.context_key(key)
    }
    fn context_key(&self, key: VK) -> Option<Tool> {
        if key == VK::F3 && self.message_event_selected() {
            return Some(Tool::Message);
        }
        if key == VK::F3 && self.target().is_some() {
            return Some(Tool::CallTarget);
        }
        if key == VK::F8 && self.available(Tool::CallPage) {
            return Some(Tool::CallPage);
        }
        if self.pair_name().is_some() {
            if key == VK::F8 {
                return Some(Tool::VisitLink);
            }
            if key == VK::F3 {
                return Some(Tool::LinkName);
            }
        }
        if key == VK::F5 && self.definition().is_some() {
            return Some(Tool::Definition);
        }
        if key == VK::F4 && self.store_target().is_some() {
            return Some(Tool::StoreTarget);
        }
        Self::tool_key(key)
    }
    fn tool_key(key: VK) -> Option<Tool> {
        [
            (VK::CHAR_1, Tool::Place(NodeKind::Start)),
            (VK::CHAR_2, Tool::Place(NodeKind::Task)),
            (VK::CHAR_3, Tool::Place(NodeKind::Exclusive)),
            (VK::CHAR_4, Tool::Place(NodeKind::End)),
            (VK::CHAR_5, Tool::Place(NodeKind::Parallel)),
            (VK::CHAR_6, Tool::Place(NodeKind::UserTask)),
            (VK::CHAR_7, Tool::Place(NodeKind::ServiceTask)),
            (VK::CHAR_I, Tool::Place(NodeKind::Inclusive)),
            (VK::CHAR_M, Tool::Place(NodeKind::ManualTask)),
            (VK::CHAR_S, Tool::Place(NodeKind::SendTask)),
            (VK::CHAR_R, Tool::Place(NodeKind::ReceiveTask)),
            (VK::CHAR_8, Tool::Place(NodeKind::Pool)),
            (VK::CHAR_9, Tool::Place(NodeKind::SubProcess)),
            (VK::CHAR_0, Tool::ToggleSub),
            (VK::CHAR_Y, Tool::Items),
            (VK::CHAR_E, Tool::CATCH),
            (VK::CHAR_H, Tool::Events),
            (VK::CHAR_K, Tool::CALL),
            (VK::CHAR_T, Tool::Annotation),
            (VK::CHAR_A, Tool::Associate),
            (VK::CHAR_C, Tool::Connect),
            (VK::CHAR_D, Tool::DataObject),
            (VK::CHAR_B, Tool::DataStore),
            (VK::CHAR_V, Tool::Select),
            (VK::CHAR_G, Tool::Grid),
            (VK::DELETE, Tool::Delete),
            (VK::F2, Tool::Name),
            (VK::F3, Tool::DataState),
            (VK::F4, Tool::Collection),
            (VK::F5, Tool::NewStore),
            (VK::F6, Tool::ManageStores),
            (VK::F7, Tool::Parameters),
            (VK::F8, Tool::LinkFlow),
            (VK::F9, Tool::JoinLink),
            (VK::PRIOR, Tool::Previous),
            (VK::NEXT, Tool::Next),
            (VK::HOME, Tool::Fit),
            (VK::OEM_PLUS, Tool::ZoomIn),
            (VK::OEM_MINUS, Tool::ZoomOut),
        ]
        .into_iter()
        .find(|(code, _)| *code == key)
        .map(|(_, t)| t)
    }
    fn arrows(&mut self, (dx, dy): (i32, i32), ctrl: bool, size: (i32, i32)) {
        if ctrl {
            self.view.pan((dx * 32, dy * 32));
            return;
        }
        if self.view.grid.enabled() && !self.free_move && self.tool.placing() {
            let (x, y) = self.placement_center();
            let step = self.view.grid_step();
            let (x, y) = self
                .view
                .screen(x + step * f64::from(dx), y + step * f64::from(dy));
            let [l, t, w, h] = Tool::Canvas.bounds(size.0, size.1);
            if x >= l as f32 && x < (l + w) as f32 && y >= t as f32 && y < (t + h) as f32 {
                self.cursor = (x.round() as i32, y.round() as i32);
            }
            return;
        }
        let step = if winsafe::GetKeyState(VK::SHIFT).0 {
            1
        } else {
            16
        };
        let delta = (dx * step, dy * step);
        if self.editable_link() {
            self.bend_key(None, delta);
            return;
        }
        if self.tool == Tool::Select && self.note().is_some() && winsafe::GetKeyState(VK::SHIFT).0 {
            self.nudge_note((dx, dy));
            return;
        }
        if self.tool == Tool::Select
            && (self.node().is_some() || self.data_reference().is_some() || self.note().is_some())
        {
            self.nudge(delta);
        }
        let [l, t, w, h] = Tool::Canvas.bounds(size.0, size.1);
        self.cursor = (
            (self.cursor.0 + delta.0).clamp(l, l + w - 1),
            (self.cursor.1 + delta.1).clamp(t, t + h - 1),
        );
    }
}

#[test]
fn data_tool_key_is_distinct_from_connections_and_delete() {
    assert!(Editor::tool_key(VK::F3) == Some(Tool::DataState));
    assert!(Editor::tool_key(VK::F4) == Some(Tool::Collection));
    assert!(Editor::tool_key(VK::F5) == Some(Tool::NewStore));
    assert!(Editor::tool_key(VK::F6) == Some(Tool::ManageStores));
    assert!(Editor::tool_key(VK::F7) == Some(Tool::Parameters));
    assert!(Editor::tool_key(VK::CHAR_D) == Some(Tool::DataObject));
    assert!(Editor::tool_key(VK::CHAR_B) == Some(Tool::DataStore));
    assert!(Editor::tool_key(VK::DELETE) == Some(Tool::Delete));
    assert!(Editor::tool_key(VK::CHAR_C) == Some(Tool::Connect));
}

#[test]
fn manual_task_key_preserves_subprocess_keys() {
    assert!(Editor::tool_key(VK::CHAR_M) == Some(Tool::Place(NodeKind::ManualTask)));
    assert!(Editor::tool_key(VK::CHAR_9) == Some(Tool::Place(NodeKind::SubProcess)));
    assert!(Editor::tool_key(VK::CHAR_0) == Some(Tool::ToggleSub));
}

#[test]
fn inclusive_key_preserves_other_gateway_keys() {
    assert!(Editor::tool_key(VK::CHAR_I) == Some(Tool::Place(NodeKind::Inclusive)));
    assert!(Editor::tool_key(VK::CHAR_3) == Some(Tool::Place(NodeKind::Exclusive)));
    assert!(Editor::tool_key(VK::CHAR_5) == Some(Tool::Place(NodeKind::Parallel)));
}

#[test]
fn message_task_keys_preserve_selection_and_connection() {
    assert!(Editor::tool_key(VK::CHAR_S) == Some(Tool::Place(NodeKind::SendTask)));
    assert!(Editor::tool_key(VK::CHAR_R) == Some(Tool::Place(NodeKind::ReceiveTask)));
    assert!(Editor::tool_key(VK::CHAR_V) == Some(Tool::Select));
    assert!(Editor::tool_key(VK::CHAR_C) == Some(Tool::Connect));
}
