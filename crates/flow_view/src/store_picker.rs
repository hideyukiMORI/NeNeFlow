use crate::{action::Action, editor::Editor, modal::Modal};
use crate::{store_entry::StoreEntry, store_setting::StoreSetting};
use alloc::{format, string::String, vec::Vec};
use flow_domain::{DataItem, DataTarget, ElementId, RootDefinition};
use winsafe::co::VK;

#[cfg(test)]
mod tests;

/// 割当時だけ候補 0 を未設定にする。管理では宣言だけを列挙する。
pub(crate) struct StorePicker {
    choices: Vec<StoreEntry>,
    current: Option<usize>,
    usage: &'static str,
    chosen: usize,
}

impl StorePicker {
    const ROWS: usize = 3;
    pub(crate) const ACTIONS: [Action; 7] = [
        Action::StoreRow(0),
        Action::StoreRow(1),
        Action::StoreRow(2),
        Action::StorePage(false),
        Action::StorePage(true),
        Action::Accept,
        Action::Dismiss,
    ];
    pub(crate) const MANAGEMENT: [Action; 11] = [
        Action::StoreRow(0),
        Action::StoreRow(1),
        Action::StoreRow(2),
        Action::StoreSetting(StoreSetting::Capacity),
        Action::StoreSetting(StoreSetting::Unlimited),
        Action::StoreSetting(StoreSetting::State),
        Action::StorePage(false),
        Action::StorePage(true),
        Action::StoreDelete,
        Action::Accept,
        Action::Dismiss,
    ];
    pub(crate) fn new(e: &Editor) -> Option<Self> {
        let DataItem::Reference {
            target: DataTarget::Store(key),
            ..
        } = e.data_reference()?
        else {
            return None;
        };
        let mut picker = Self::list(e);
        picker.chosen = if let Some(id) = key {
            picker.choices.iter().position(|item| &item.id == id)? + 1
        } else {
            0
        };
        picker.current = Some(picker.chosen);
        Some(picker)
    }

    pub(crate) fn management(e: &Editor) -> Option<Self> {
        if !e.available(crate::tool::Tool::ManageStores) {
            return None;
        }
        let mut picker = Self::list(e);
        if let Some(DataItem::Reference {
            target: DataTarget::Store(Some(key)),
            ..
        }) = e.data_reference()
        {
            picker.restore(key);
        }
        Some(picker)
    }

    pub(crate) fn restore(&mut self, id: &ElementId) {
        if self.managing()
            && let Some(index) = self.choices.iter().position(|item| &item.id == id)
        {
            self.chosen = index;
        }
    }

    fn list(e: &Editor) -> Self {
        let (before, after) = e.sheet.process.root_definitions();
        let counts = e.sheet.process.store_reference_counts();
        let choices = before
            .iter()
            .chain(after)
            .filter_map(|item| {
                if let RootDefinition::Store {
                    id,
                    name,
                    attributes,
                } = item
                {
                    Some(StoreEntry {
                        id: id.clone(),
                        name: name.clone(),
                        count: counts.get(id).copied().unwrap_or(0),
                        attributes: attributes.clone(),
                    })
                } else {
                    None
                }
            })
            .collect();
        Self {
            choices,
            current: None,
            chosen: 0,
            usage: e.text().store_usage,
        }
    }
    pub(crate) fn managing(&self) -> bool {
        self.current.is_none()
    }
    fn len(&self) -> usize {
        self.choices.len() + usize::from(!self.managing())
    }
    pub(crate) fn chosen_store(&self) -> Option<&StoreEntry> {
        self.choice(self.chosen)
    }
    pub(crate) fn panel(&self, w: i32, h: i32) -> [i32; 4] {
        let [x, y, width, height] = Self::frame(w, h);
        let extra = if self.managing() { 64 } else { 0 };
        [x, y - extra, width, height + extra]
    }
    pub(crate) fn frame(w: i32, h: i32) -> [i32; 4] {
        let [x, y, width, height] = Modal::frame(w, h);
        let top = (y - 112).max(72);
        [x, top, width, height + y - top]
    }
    pub(crate) fn row_bounds(w: i32, h: i32, row: usize) -> [i32; 4] {
        let [x, y, width, height] = Self::frame(w, h);
        let pitch = (height - 106) / 3;
        [x + 16, y + 52 + row as i32 * pitch, width - 32, pitch - 4]
    }
    fn start(&self) -> usize {
        self.chosen / Self::ROWS * Self::ROWS
    }
    pub(crate) fn position(&self) -> String {
        format!("{} / {}", self.chosen + 1, self.len())
    }
    pub(crate) fn value(&self) -> &str {
        self.chosen_store().map_or("", |item| item.id.as_str())
    }
    fn choice(&self, index: usize) -> Option<&StoreEntry> {
        self.choices
            .get(index.checked_sub(usize::from(!self.managing()))?)
    }
    pub(crate) fn selected(&self, row: usize) -> bool {
        self.start() + row == self.chosen
    }
    pub(crate) fn row(&self, row: usize, unset: &str) -> Option<(String, String)> {
        let index = self.start() + row;
        let mark = if Some(index) == self.current {
            "✓  "
        } else {
            ""
        };
        if index == 0 && !self.managing() {
            return Some((format!("{mark}{unset}"), String::new()));
        }
        let StoreEntry {
            id, name, count, ..
        } = self.choice(index)?;
        let title = name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(id.as_str());
        let detail = if self.managing() {
            format!("{} {}    ·    ID   {}", self.usage, count, id.as_str())
        } else {
            format!("ID   {}", id.as_str())
        };
        Some((format!("{mark}{title}"), detail))
    }
    pub(crate) fn enabled(&self, action: Action) -> bool {
        if let Action::StoreRow(row) = action {
            return row < Self::ROWS && self.start() + row < self.len();
        }
        if let Action::StorePage(next) = action {
            return if next {
                self.start() + Self::ROWS < self.len()
            } else {
                self.start() > 0
            };
        }
        self.managing()
            && action == Action::StoreDelete
            && self.chosen_store().is_some_and(|item| item.count == 0)
    }
    pub(crate) fn select(&mut self, action: Action) {
        if !self.enabled(action) {
            return;
        }
        if let Action::StoreRow(row) = action {
            self.chosen = self.start() + row;
        } else if let Action::StorePage(next) = action {
            self.chosen = if next {
                self.start() + Self::ROWS
            } else {
                self.start() - Self::ROWS
            };
        }
    }
    pub(crate) fn key(&mut self, key: VK) -> bool {
        let last = self.len().saturating_sub(1);
        self.chosen = if key == VK::UP {
            self.chosen.saturating_sub(1)
        } else if key == VK::DOWN {
            (self.chosen + 1).min(last)
        } else if key == VK::PRIOR {
            self.chosen.saturating_sub(Self::ROWS)
        } else if key == VK::NEXT {
            (self.chosen + Self::ROWS).min(last)
        } else if key == VK::HOME {
            0
        } else if key == VK::END {
            last
        } else {
            return false;
        };
        true
    }
}
