use super::{Drawing, Edit, Editor, Tool};

impl Editor {
    pub(crate) fn pair_name(&self) -> Option<&str> {
        self.node()?.link_name()
    }
    pub(crate) fn peer(&self) -> Option<&flow_domain::FlowNode> {
        self.pair_name()?;
        self.sheet.process.link_peer(self.selected.as_ref()?)
    }
    pub(super) fn pair_label(&self, tool: Tool) -> alloc::string::String {
        if tool == Tool::LinkName {
            return alloc::format!(
                "{}  F3   {}",
                self.text().pair_name,
                self.pair_name().unwrap_or("")
            );
        }
        alloc::format!(
            "{}  {}",
            tool.label(self.text()),
            if tool == Tool::JoinLink { "F9" } else { "F8" }
        )
    }
    pub(super) fn pair_enabled(&self, tool: Tool) -> bool {
        let Some(id) = self.selected.as_ref() else {
            return false;
        };
        if self.sheet.status != crate::FileStatus::Idle {
            return false;
        }
        if tool == Tool::VisitLink {
            return self.peer().is_some();
        }
        if self.sheet.process.names_only() || self.sheet.process.collaboration_scope().is_some() {
            return false;
        }
        if tool == Tool::LinkFlow {
            return self.flow().is_some() && self.sheet.process.can_link_flow(id);
        }
        if tool == Tool::LinkName {
            return self.peer().is_some();
        }
        self.pair_name().is_some() && self.sheet.process.join_head(id).is_some()
    }
    pub(super) fn pair_action(&mut self, tool: Tool, size: (i32, i32), value: Option<&str>) {
        if !self.available(tool) {
            return;
        }
        let Some(id) = self.selected.clone() else {
            return;
        };
        if tool == Tool::VisitLink {
            if let Some(peer) = self.peer().map(|n| n.id().clone()) {
                self.cancel();
                self.locate_shape(peer, size);
            }
            return;
        }
        if tool == Tool::JoinLink {
            let head = self.sheet.process.join_head(&id).cloned();
            if self.apply(Drawing::Edit(Edit::JoinLink(&id))) {
                self.selected = head;
            }
            return;
        }
        let Some(name) = value else { return };
        if self.pair_name() != Some(name) && !self.sheet.process.link_name_available(&id, name) {
            self.notice = self.text().pair_invalid;
            return;
        }
        if tool == Tool::LinkName {
            self.apply(Drawing::Edit(Edit::RenameLink { id: &id, name }));
        } else if self.apply(Drawing::Edit(Edit::LinkFlow { flow: &id, name }))
            && let Some(target) = self.flow().map(|f| f.target().clone())
        {
            self.locate_shape(target, size);
        }
    }
}

#[cfg(test)]
mod tests;
