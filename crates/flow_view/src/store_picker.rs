use crate::list_cursor::ListCursor;
use crate::{action::Action, editor::Editor};
use crate::{store_entry::StoreEntry, store_setting::StoreSetting};
use alloc::{format, string::String, vec::Vec};
use flow_domain::{DataItem, DataTarget, ElementId, RootDefinition};

#[cfg(test)]
mod tests;

/// 割当時だけ候補 0 を未設定にする。管理では宣言だけを列挙する。
pub(crate) struct StorePicker {
    choices: Vec<StoreEntry>,
    current: Option<usize>,
    usage: &'static str,
    pub(crate) cursor: ListCursor,
}

impl StorePicker {
    pub(crate) const ACTIONS: [Action; 7] = [
        Action::ListRow(0),
        Action::ListRow(1),
        Action::ListRow(2),
        Action::ListPage(false),
        Action::ListPage(true),
        Action::Accept,
        Action::Dismiss,
    ];
    pub(crate) const MANAGEMENT: [Action; 11] = [
        Action::ListRow(0),
        Action::ListRow(1),
        Action::ListRow(2),
        Action::StoreSetting(StoreSetting::Capacity),
        Action::StoreSetting(StoreSetting::Unlimited),
        Action::StoreSetting(StoreSetting::State),
        Action::ListPage(false),
        Action::ListPage(true),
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
        let mut picker = Self::list(e, true);
        picker.cursor.chosen = if let Some(id) = key {
            picker.choices.iter().position(|item| &item.id == id)? + 1
        } else {
            0
        };
        picker.current = Some(picker.cursor.chosen);
        Some(picker)
    }

    pub(crate) fn management(e: &Editor) -> Option<Self> {
        if !e.available(crate::tool::Tool::ManageStores) {
            return None;
        }
        let mut picker = Self::list(e, false);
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
            self.cursor.chosen = index;
        }
    }

    fn list(e: &Editor, unset: bool) -> Self {
        let (before, after) = e.sheet.process.root_definitions();
        let counts = e.sheet.process.store_reference_counts();
        let choices: Vec<_> = before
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
            cursor: ListCursor::new(choices.len() + usize::from(unset)),
            choices,
            current: None,
            usage: e.text().store_usage,
        }
    }
    pub(crate) fn managing(&self) -> bool {
        self.current.is_none()
    }
    pub(crate) fn value(&self) -> &str {
        self.chosen_store().map_or("", |item| item.id.as_str())
    }
    pub(crate) fn chosen_store(&self) -> Option<&StoreEntry> {
        self.choice(self.cursor.chosen)
    }
    pub(crate) fn panel(&self, w: i32, h: i32) -> [i32; 4] {
        let [x, y, width, height] = ListCursor::frame(w, h);
        let extra = if self.managing() { 64 } else { 0 };
        [x, y - extra, width, height + extra]
    }
    fn choice(&self, index: usize) -> Option<&StoreEntry> {
        self.choices
            .get(index.checked_sub(usize::from(!self.managing()))?)
    }
    pub(crate) fn row(&self, row: usize, unset: &str) -> Option<(String, String)> {
        let index = self.cursor.start() + row;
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
        self.cursor.enabled(action)
            || (self.managing()
                && action == Action::StoreDelete
                && self.chosen_store().is_some_and(|item| item.count == 0))
    }
}
