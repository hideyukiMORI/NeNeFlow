use crate::{Intent, Theme, action::Action, controls::Controls, theme::COUNT};
use alloc::{format, string::String, vec::Vec};
use winsafe::co::VK;

pub(super) const PAGE: usize = 14;

pub(super) struct Picker {
    pub(super) query: String,
    matches: Vec<usize>,
    page: usize,
}

impl Picker {
    pub(super) fn new(theme: Theme) -> Self {
        Self {
            query: String::new(),
            matches: (0..COUNT).collect(),
            page: theme.index() / PAGE,
        }
    }

    pub(super) fn base(&self, slot: usize) -> Option<usize> {
        self.matches.get(self.page * PAGE + slot).copied()
    }
    pub(super) fn label(&self, slot: usize) -> &'static str {
        self.base(slot)
            .map_or("", |i| Theme::NAVY.with_base(i).base_name())
    }
    pub(super) fn position(&self) -> String {
        format!(
            "{} / {}",
            usize::from(!self.matches.is_empty()) + self.page,
            self.matches.len().div_ceil(PAGE)
        )
    }
    pub(super) fn available(&self, action: Action) -> bool {
        if let Action::Base(i) = action {
            self.base(i).is_some()
        } else if action == Action::ClearSearch {
            !self.query.is_empty()
        } else if action == Action::PageBack {
            self.page > 0
        } else if action == Action::PageNext {
            self.base(PAGE).is_some()
        } else {
            true
        }
    }
    fn filter(&mut self, text: &str) {
        self.query = text
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == ' ')
            .take(48)
            .collect();
        self.page = 0;
        let key = self.query.trim().to_ascii_lowercase().replace(' ', "-");
        self.matches = (0..COUNT)
            .filter(|&i| {
                Theme::NAVY
                    .with_base(i)
                    .base_name()
                    .to_ascii_lowercase()
                    .contains(&key)
            })
            .collect();
        if let Some(index) = self.matches.iter().position(|&i| {
            Theme::NAVY
                .with_base(i)
                .base_name()
                .eq_ignore_ascii_case(&key)
        }) {
            self.matches[..=index].rotate_right(1);
        }
    }
}

impl Controls {
    pub(super) fn pick(&mut self, action: Action) -> Option<Intent> {
        if matches!(action, Action::Themes | Action::Reset) {
            let t = if action == Action::Themes {
                self.theme
            } else {
                Theme::NAVY
            };
            self.picker = Picker::new(t);
            self.focus = Action::Base(t.index() % PAGE);
            self.preview = Some(t);
        } else if let Action::Base(i) = action {
            self.preview = Some(self.preview?.with_base(self.picker.base(i)?));
        } else if let Action::Accent(i) = action {
            self.preview = Some(self.preview?.with_accent(i));
        } else {
            return self.page_or_finish(action);
        }
        None
    }

    fn page_or_finish(&mut self, action: Action) -> Option<Intent> {
        if matches!(action, Action::PageNext | Action::PageBack) {
            self.picker.page = self
                .picker
                .page
                .saturating_add_signed(if action == Action::PageNext { 1 } else { -1 });
            self.focus = Action::Base(0);
            self.pressed = None;
        } else if action == Action::Back {
            self.close_theme();
        } else if action == Action::Apply {
            return Some(Intent::SaveTheme(self.preview?));
        }
        None
    }

    pub(super) fn close_theme(&mut self) {
        if self.preview.take().is_some() {
            self.focus = Action::Themes;
            self.pressed = None;
            self.hover = None;
        }
    }

    pub(super) fn search(&mut self, text: &str) {
        self.picker.filter(text);
        self.focus = Action::Search;
        self.pressed = None;
    }

    pub(super) fn type_search(&mut self, ch: char) {
        let mut query = self.picker.query.clone();
        if ch == '\u{8}' {
            query.pop();
        } else if ch.is_ascii_alphanumeric()
            || ch == '-'
            || (ch == ' ' && self.focus == Action::Search)
        {
            query.push(ch);
        } else {
            return;
        }
        self.search(&query);
    }

    pub(super) fn picker_key(&mut self, key: VK) -> Option<Action> {
        if key == VK::ESCAPE {
            return Some(Action::Back);
        }
        if key == VK::TAB {
            self.tab();
            return None;
        }
        if self.focus == Action::Search {
            if key == VK::SPACE {
                return None;
            }
            if matches!(key, VK::RETURN | VK::DOWN) {
                return self.picker.base(0).map(|_| Action::Base(0));
            }
        }
        self.choose_or_move(key)
    }

    fn choose_or_move(&mut self, key: VK) -> Option<Action> {
        if matches!(key, VK::RETURN | VK::SPACE) {
            return Some(self.focus);
        }
        if matches!(key, VK::PRIOR | VK::NEXT) {
            return Some(if key == VK::PRIOR {
                Action::PageBack
            } else {
                Action::PageNext
            });
        }
        let next = self.arrow(key)?;
        if self.enabled(next) {
            self.focus = next;
            if matches!(next, Action::Base(_) | Action::Accent(_)) {
                self.pick(next);
            }
        }
        None
    }

    fn arrow(&mut self, key: VK) -> Option<Action> {
        let step = if key == VK::LEFT {
            -1
        } else if key == VK::RIGHT {
            1
        } else if key == VK::UP {
            -2
        } else if key == VK::DOWN {
            2
        } else {
            return None;
        };
        self.arrow_target(step)
    }

    fn arrow_target(&mut self, step: isize) -> Option<Action> {
        let next = if let Action::Base(i) = self.focus {
            self.move_base(i, step)
        } else if let Action::Accent(i) = self.focus {
            if step == -2 {
                let selected = self.preview?.index();
                let slot = (0..PAGE).find(|&i| self.picker.base(i) == Some(selected))?;
                Action::Base(slot)
            } else if step == 2 {
                Action::Apply
            } else {
                Action::Accent(i.saturating_add_signed(step).min(5))
            }
        } else {
            let i = Action::PICKER.iter().position(|a| *a == self.focus)?;
            *Action::PICKER.get(i.saturating_add_signed(step.signum()))?
        };
        Some(next)
    }

    fn move_base(&mut self, i: usize, step: isize) -> Action {
        let pos = self.picker.page * PAGE + i;
        if pos == 0 && step < 0 {
            return Action::Search;
        }
        let next = pos.saturating_add_signed(step);
        if next >= self.picker.matches.len() {
            return Action::Base(i);
        }
        self.picker.page = next / PAGE;
        Action::Base(next % PAGE)
    }
}

#[test]
fn every_full_name_is_searchable_and_enter_prefers_an_exact_match() {
    let mut s = Controls::initial();
    s.activate(Action::Themes, None);
    for i in 0..COUNT {
        let name = Theme::NAVY.with_base(i).base_name();
        s.search(name);
        assert_eq!(s.picker.query, name);
        assert_eq!(s.picker.label(0), name);
        assert!(s.key(VK::RETURN) == Some(Action::Base(0)));
    }
}

#[test]
fn browsing_preserves_manual_accent_and_auto_follows_the_theme() {
    let mut s = Controls::initial();
    s.activate(Action::Themes, None);
    s.activate(Action::Accent(3), None);
    s.activate(Action::Base(PAGE - 1), None);
    s.key(VK::RIGHT);
    assert_eq!(s.preview, Some(Theme::NAVY.with_base(PAGE).with_accent(3)));
    s.activate(Action::Accent(0), None);
    s.search("tokyo-night");
    s.activate(Action::Base(0), None);
    assert_eq!(s.preview, Theme::from_names("tokyo-night", "auto"));
    assert_ne!(s.preview.map(Theme::control), Some(Theme::NAVY.control()));
}

#[test]
fn search_keeps_preview_until_selection_and_rejects_invalid_choices() {
    let mut s = Controls::initial();
    s.activate(Action::Themes, None);
    s.search("Tokyo N");
    assert_eq!(s.picker.label(0), "tokyo-night");
    assert!(!s.enabled(Action::Base(4)));
    assert_eq!(s.preview, Some(Theme::NAVY));
    let next = s.key(VK::RETURN);
    assert!(next == Some(Action::Base(0)));
    s.activate(Action::Base(0), None);
    s.activate(Action::Accent(2), None);
    let t = Theme::from_names("tokyo-night", "Iris");
    assert_eq!(s.preview, t);
    s.search("xyzxyz");
    assert!(s.key(VK::RETURN).is_none());
    assert!(!s.enabled(Action::PageNext));
}

#[test]
fn failed_apply_keeps_preview_until_cancelled() {
    let mut s = Controls::initial();
    s.activate(Action::Themes, None);
    s.activate(Action::Accent(2), None);
    let t = Some(Theme::NAVY.with_accent(2));
    assert!(matches!(
        s.activate(Action::Apply, None),
        Some(Intent::SaveTheme(_))
    ));
    s.present(crate::Presentation::Theme(Err("failure")));
    assert_eq!(s.preview, t);
    assert_eq!(s.theme, Theme::NAVY);
    s.activate(Action::Back, None);
    assert_eq!(s.preview, None);
}
