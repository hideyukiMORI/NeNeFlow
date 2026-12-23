use crate::{action::Action, modal::Modal};
use alloc::{format, string::String};
use winsafe::co::VK;

pub(crate) struct ListCursor {
    pub(crate) chosen: usize,
    len: usize,
}
impl ListCursor {
    const ROWS: usize = 3;
    pub(crate) fn new(len: usize) -> Self {
        Self { chosen: 0, len }
    }
    pub(crate) fn len(&self) -> usize {
        self.len
    }
    pub(crate) fn focus(&self) -> Action {
        if self.len == 0 {
            Action::Dismiss
        } else {
            Action::ListRow(self.chosen - self.start())
        }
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
    pub(crate) fn start(&self) -> usize {
        self.chosen / Self::ROWS * Self::ROWS
    }
    pub(crate) fn position(&self) -> String {
        format!("{} / {}", (self.chosen + 1).min(self.len), self.len)
    }

    pub(crate) fn selected(&self, row: usize) -> bool {
        self.start() + row == self.chosen
    }

    pub(crate) fn enabled(&self, action: Action) -> bool {
        if let Action::ListRow(row) = action {
            return row < Self::ROWS && self.start() + row < self.len;
        }
        if let Action::ListPage(next) = action {
            return if next {
                self.start() + Self::ROWS < self.len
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
        if let Action::ListRow(row) = action {
            self.chosen = self.start() + row;
        } else if let Action::ListPage(next) = action {
            self.chosen = if next {
                self.start() + Self::ROWS
            } else {
                self.start() - Self::ROWS
            };
        }
    }
    pub(crate) fn key(&mut self, key: VK) -> bool {
        let last = self.len.saturating_sub(1);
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
