use crate::{action::Action, editor::Editor, modal::Modal};
use alloc::{format, string::String, vec::Vec};
use flow_domain::{DataItem, DataTarget, ElementId, RootDefinition};
use winsafe::co::VK;

#[cfg(test)]
mod tests;

/// 候補 0 は未設定。選択中の候補を確定するまで元の参照は変えない。
pub(crate) struct StorePicker {
    choices: Vec<(ElementId, Option<String>)>,
    current: usize,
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
    pub(crate) fn new(e: &Editor) -> Option<Self> {
        let DataItem::Reference {
            target: DataTarget::Store(key),
            ..
        } = e.data_reference()?
        else {
            return None;
        };
        let (before, after) = e.sheet.process.root_definitions();
        let choices: Vec<_> = before
            .iter()
            .chain(after)
            .filter_map(|item| {
                if let RootDefinition::Store { id, name } = item {
                    Some((id.clone(), name.clone()))
                } else {
                    None
                }
            })
            .collect();
        let current = if let Some(id) = key {
            choices.iter().position(|(k, _)| k == id)? + 1
        } else {
            0
        };
        Some(Self {
            choices,
            current,
            chosen: current,
        })
    }
    pub(crate) fn frame(w: i32, h: i32) -> [i32; 4] {
        let [x, y, width, height] = Modal::frame(w, h);
        [x, y - 112, width, height + 112]
    }
    pub(crate) fn row_bounds(w: i32, h: i32, row: usize) -> [i32; 4] {
        let [x, y, width, _] = Self::frame(w, h);
        [x + 16, y + 52 + row as i32 * 54, width - 32, 50]
    }
    fn start(&self) -> usize {
        self.chosen / Self::ROWS * Self::ROWS
    }
    pub(crate) fn position(&self) -> String {
        format!("{} / {}", self.chosen + 1, self.choices.len() + 1)
    }
    pub(crate) fn value(&self) -> &str {
        self.choice(self.chosen).map_or("", |(id, _)| id.as_str())
    }
    fn choice(&self, index: usize) -> Option<&(ElementId, Option<String>)> {
        self.choices.get(index.checked_sub(1)?)
    }
    pub(crate) fn selected(&self, row: usize) -> bool {
        self.start() + row == self.chosen
    }
    pub(crate) fn row(&self, row: usize, unset: &str) -> Option<(String, String)> {
        let index = self.start() + row;
        let mark = if index == self.current { "✓  " } else { "" };
        if index == 0 {
            return Some((format!("{mark}{unset}"), String::new()));
        }
        let (id, name) = self.choice(index)?;
        let title = name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(id.as_str());
        Some((format!("{mark}{title}"), format!("ID   {}", id.as_str())))
    }
    pub(crate) fn enabled(&self, action: Action) -> bool {
        if let Action::StoreRow(row) = action {
            return row < Self::ROWS && self.start() + row <= self.choices.len();
        }
        if let Action::StorePage(next) = action {
            return if next {
                self.start() + Self::ROWS <= self.choices.len()
            } else {
                self.start() > 0
            };
        }
        false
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
        let last = self.choices.len();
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
