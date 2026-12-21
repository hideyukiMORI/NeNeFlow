use crate::{action::Action, modal::Modal, tool::Tool};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Ja,
    En,
    Zh,
    Ko,
    De,
    Es,
    Fr,
    Pt,
    It,
    Nl,
    Id,
    Vi,
}

impl Language {
    pub fn tag(self) -> &'static str {
        self.text().tag
    }
    pub fn from_tag(tag: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|language| language.tag() == tag)
    }
    pub fn save_error(self) -> &'static str {
        self.text().language_failed
    }
    pub fn preview_path_error(self) -> &'static str {
        self.text().printing.new_html
    }
    pub fn preview_write_error(self) -> &'static str {
        self.text().printing.write_failed
    }
    pub(crate) const ALL: [Self; 12] = [
        Self::Ja,
        Self::En,
        Self::Zh,
        Self::Ko,
        Self::De,
        Self::Es,
        Self::Fr,
        Self::Pt,
        Self::It,
        Self::Nl,
        Self::Id,
        Self::Vi,
    ];
    pub(crate) const ACTIONS: [Action; 13] = {
        let mut items = [Action::Dismiss; 13];
        let mut i = 0;
        while i < Self::ALL.len() {
            items[i] = Action::Draw(Tool::Choose(Self::ALL[i]));
            i += 1;
        }
        items
    };
    pub(crate) fn frame(w: i32, h: i32) -> [i32; 4] {
        let [x, y, width, height] = Modal::frame(w, h);
        [x, y - 76, width, height + 76]
    }
    pub(crate) fn bounds(self, w: i32, h: i32) -> [i32; 4] {
        let [x, y, ..] = Self::frame(w, h);
        let n = self as i32;
        [x + 16 + n % 3 * 151, y + 52 + n / 3 * 33, 146, 28]
    }
    pub(crate) fn next(self, delta: i32) -> Self {
        Self::ALL[(self as i32 + delta).rem_euclid(Self::ALL.len() as i32) as usize]
    }
}

#[test]
fn language_picker_has_distinct_accessible_targets_and_blocks_canvas() {
    let mut s = crate::controls::Controls::initial();
    s.modal = Some(Modal::languages(Action::Draw(Tool::Language)));
    s.height = 420;
    for w in [680, 959, 960, 1280, 1920] {
        s.width = w;
        let [x, y, width, height] = Language::frame(w, s.height);
        assert!(x >= 0 && y >= 0 && x + width <= w && y + height <= s.height);
        assert!(s.hit(32, 49).is_none());
        check_actions(&s);
    }
    assert_eq!(Language::Ja.next(-1), Language::Vi);
    assert_eq!(Language::En.next(3), Language::De);
    assert_eq!(Language::De.next(-3), Language::En);
}

#[cfg(test)]
fn check_actions(s: &crate::controls::Controls) {
    let w = s.width;
    let [x, y, width, height] = Language::frame(w, s.height);
    let mut ids = alloc::vec::Vec::new();
    for &a in s.actions() {
        let [left, top, aw, ah] = a.bounds(w, s.height);
        assert!(left > x && top > y && left + aw < x + width && top + ah < y + height);
        for p in [(left, top), (left + aw - 1, top + ah - 1)] {
            assert!(s.hit(p.0, p.1) == Some(a));
        }
        assert!(a.node_id().0 > 0 && !ids.contains(&a.node_id()));
        ids.push(a.node_id());
    }
    assert_eq!(ids.len(), 13);
}

#[test]
fn language_uses_stable_tags_without_guessing() {
    for lang in Language::ALL {
        assert_eq!(Language::from_tag(lang.tag()), Some(lang));
    }
    for tag in ["", "en", "en-us", "en-US ", "zh-TW", "12", "xx-XX"] {
        assert_eq!(Language::from_tag(tag), None);
    }
}
