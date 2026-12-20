use alloc::{string::String, vec::Vec};
use core::ops::Range;
use winsafe::{
    HWND,
    co::{CF, VK},
};

pub(crate) struct Input {
    pub(crate) text: String,
    pub(crate) caret: usize,
    anchor: usize,
    high: Option<u16>,
    pub(crate) overflow: bool,
    undo: Vec<String>,
    redo: Vec<String>,
}
impl Input {
    pub(crate) fn new(text: String) -> Self {
        Self {
            caret: text.len(),
            text,
            anchor: 0,
            high: None,
            overflow: false,
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }
    pub(crate) fn selection(&self) -> Range<usize> {
        self.anchor.min(self.caret)..self.anchor.max(self.caret)
    }
    pub(crate) fn position(&mut self, at: usize, extend: bool) {
        self.caret = at;
        if !extend {
            self.anchor = at;
        }
    }
    pub(crate) fn replace(&mut self, value: &str) {
        let range = self.selection();
        if value.is_empty() && range.is_empty() {
            return;
        }
        let clean: String = value.chars().filter(|ch| !ch.is_control()).collect();
        self.overflow = self.text.len() - range.len() + clean.len() > 16384;
        if self.overflow {
            return;
        }
        if self.undo.len() == 32 {
            self.undo.remove(0);
        }
        self.undo.push(self.text.clone());
        self.redo.clear();
        let at = range.start + clean.len();
        self.text.replace_range(range, &clean);
        self.position(at, false);
    }
    pub(crate) fn set(&mut self, value: &str) {
        self.anchor = 0;
        self.caret = self.text.len();
        self.replace(value);
    }
    pub(crate) fn character(&mut self, unit: u16) {
        if (0xd800..=0xdbff).contains(&unit) {
            self.high = Some(unit);
            return;
        }
        let prior = self.high.take();
        for ch in char::decode_utf16(prior.into_iter().chain(core::iter::once(unit))).flatten() {
            if !ch.is_control() {
                self.replace(ch.encode_utf8(&mut [0; 4]));
            }
        }
    }
    pub(crate) fn key(&mut self, key: VK, hwnd: &HWND) {
        if winsafe::GetKeyState(VK::CONTROL).0 {
            self.shortcut(key, hwnd);
            return;
        }
        let extend = winsafe::GetKeyState(VK::SHIFT).0;
        let range = self.selection();
        let left = self.text[..self.caret]
            .char_indices()
            .next_back()
            .map_or(0, |(i, _)| i);
        let right = self.caret
            + self.text[self.caret..]
                .chars()
                .next()
                .map_or(0, char::len_utf8);
        if key == VK::BACK || key == VK::DELETE {
            if range.is_empty() {
                self.anchor = if key == VK::BACK { left } else { right };
            }
            self.replace("");
            return;
        }
        let at = if key == VK::HOME {
            0
        } else if key == VK::END {
            self.text.len()
        } else if key == VK::LEFT {
            if extend || range.is_empty() {
                left
            } else {
                range.start
            }
        } else if key == VK::RIGHT {
            if extend || range.is_empty() {
                right
            } else {
                range.end
            }
        } else {
            return;
        };
        self.position(at, extend);
    }
    fn history_key(&mut self, key: VK) {
        if key == VK::CHAR_A {
            self.anchor = 0;
            self.caret = self.text.len();
        }
        if key == VK::CHAR_Z
            && let Some(old) = self.undo.pop()
        {
            self.redo.push(core::mem::replace(&mut self.text, old));
            self.position(self.text.len(), false);
        }
        if key == VK::CHAR_Y
            && let Some(next) = self.redo.pop()
        {
            self.undo.push(core::mem::replace(&mut self.text, next));
            self.position(self.text.len(), false);
        }
    }
    fn shortcut(&mut self, key: VK, hwnd: &HWND) {
        self.history_key(key);
        if key == VK::CHAR_V
            && let Ok(clipboard) = hwnd.OpenClipboard()
            && let Ok(data) = clipboard.GetClipboardData(CF::UNICODETEXT)
        {
            let units: Vec<_> = data
                .as_chunks::<2>()
                .0
                .iter()
                .map(|b| u16::from_le_bytes([b[0], b[1]]))
                .take_while(|v| *v != 0)
                .take(16385)
                .collect();
            if units.len() > 16384 {
                self.overflow = true;
            } else if let Ok(text) = String::from_utf16(&units) {
                self.replace(&text);
            }
        }
        if key == VK::CHAR_C || key == VK::CHAR_X {
            self.copy(key, hwnd);
        }
    }
    fn copy(&mut self, key: VK, hwnd: &HWND) {
        let selected = &self.text[self.selection()];
        if selected.is_empty() {
            return;
        }
        let bytes: Vec<_> = selected
            .encode_utf16()
            .chain(core::iter::once(0))
            .flat_map(u16::to_le_bytes)
            .collect();
        if let Ok(clipboard) = hwnd.OpenClipboard()
            && clipboard.EmptyClipboard().is_ok()
            && clipboard.SetClipboardData(CF::UNICODETEXT, &bytes).is_ok()
            && key == VK::CHAR_X
        {
            self.replace("");
        }
    }
}

#[test]
fn committed_utf16_replaces_selection_and_keeps_separate_history() {
    let mut field = Input::new("タスク".into());
    for unit in "購買📎申請".encode_utf16() {
        field.character(unit);
    }
    assert_eq!(field.text, "購買📎申請");
    field.position("購買".len(), false);
    field.position("購買📎".len(), true);
    field.replace("の");
    assert_eq!(field.text, "購買の申請");
    field.history_key(VK::CHAR_Z);
    assert_eq!(field.text, "購買📎申請");
    field.history_key(VK::CHAR_Y);
    assert_eq!(field.text, "購買の申請");
    field.set("部長\r\n承認");
    field.set(&"x".repeat(16385));
    assert!(field.overflow);
    assert_eq!(field.text, "部長承認");
}
