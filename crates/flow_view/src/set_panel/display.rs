use super::{Button, CanvasText, IoSet, SetPanel, String, format};

fn direction(input: bool, t: &CanvasText) -> &'static str {
    if input { t.io_input } else { t.io_output }
}
fn group_name(set: &IoSet, i: usize, t: &CanvasText) -> String {
    let name = set
        .name
        .as_deref()
        .filter(|n| !n.trim().is_empty())
        .unwrap_or(t.io_unnamed);
    format!("#{}   {name}", i + 1)
}
impl SetPanel {
    pub(crate) fn hint_width(&self) -> f32 {
        if self.inside == Some(false) {
            446.
        } else {
            252.
        }
    }
    pub(crate) fn hint(&self, t: &CanvasText) -> String {
        if self.locked {
            return t.read_only.into();
        }
        let set = self.set();
        match self.inside {
            None if !self.available(Button::Delete) => t.io_set_lock.into(),
            None => format!("Insert  {}    ·    F2  {}", t.io_add, t.store_rename),
            Some(false) => format!(
                "{} #{}  →  {}",
                direction(self.input, t),
                self.target().index + 1,
                direction(!self.input, t)
            ),
            Some(true) if self.items().is_empty() => t.io_empty.into(),
            Some(true) if !self.accept() => t.io_last.into(),
            Some(true) => group_name(set, self.target().index, t),
        }
    }
    pub(crate) fn tab(&self, left: bool, t: &CanvasText) -> String {
        let (label, len) = if self.inside.is_none() {
            (direction(left, t), self.spec.sets(left).len())
        } else if left {
            (t.io_items, self.items().len())
        } else {
            (t.io_peers, self.spec.sets(!self.input).len())
        };
        format!("{label}   {len}")
    }
    pub(crate) fn row(&self, row: usize, t: &CanvasText) -> Option<(String, String)> {
        let i = self.cursor().start() + row;
        match self.inside {
            None => {
                let set = self.spec.sets(self.input).get(i)?;
                let id = set.id.as_ref().map_or(t.unset, |id| id.as_str());
                Some((
                    group_name(set, i, t),
                    format!(
                        "ID  {id}   ·   {} {}   ·   {} {}",
                        t.io_items,
                        set.members.len(),
                        t.io_peers,
                        set.counterparts.len()
                    ),
                ))
            }
            Some(true) => self.parameter_row(i, t),
            Some(false) => {
                let peer = self.spec.sets(!self.input).get(i)?;
                let id = peer.id.as_ref().map_or(t.unset, |id| id.as_str());
                let reverse = self
                    .set()
                    .id
                    .as_ref()
                    .is_some_and(|key| peer.counterparts.contains(key));
                let value = |b| if b { t.yes } else { t.no };
                Some((
                    group_name(peer, i, t),
                    format!(
                        "ID  {id}   ·   → {}    ← {}",
                        value(self.linked(i)),
                        value(reverse)
                    ),
                ))
            }
        }
    }
    fn parameter_row(&self, i: usize, t: &CanvasText) -> Option<(String, String)> {
        let item = self.items().get(i)?;
        let set = self.set();
        let id = &item.id;
        let label = item
            .name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(t.io_unnamed);
        let member = set.members.contains(id);
        let role = if !member {
            t.io_outside
        } else if set.optional.contains(id) {
            t.io_optional
        } else {
            t.io_required
        };
        let during = if set.while_executing.contains(id) {
            t.io_during
        } else {
            ""
        };
        Some((
            label.into(),
            format!("ID  {}   ·   {role}    {during}", id.as_str()),
        ))
    }
    pub(crate) fn accept_label(&self, t: &CanvasText) -> &'static str {
        if let Some(prompt) = self.prompt {
            return if prompt == Button::Delete {
                t.delete
            } else {
                t.accept
            };
        }
        match self.inside {
            None => t.open,
            Some(true)
                if self
                    .item()
                    .is_some_and(|id| self.set().members.contains(id)) =>
            {
                t.io_unlink
            }
            Some(true) => t.io_join,
            Some(false) if self.linked(self.cursor().chosen) => t.io_unlink,
            Some(false) => t.connect,
        }
    }
    pub(super) fn title(&self, t: &CanvasText) -> String {
        format!(
            "{}   ·   {}",
            direction(self.input, t),
            group_name(self.set(), self.target().index, t)
        )
    }
}
