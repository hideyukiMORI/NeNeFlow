use crate::theme::Theme;
use crate::{Intent, LayoutVisibility, action::Action};
use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use winsafe::co;

mod details;
mod objects;
mod parameters;
mod sets;

pub(super) struct Controls {
    pub(crate) modal: Option<crate::modal::Modal>,
    pub(crate) editor: Option<crate::editor::Editor>,
    pub(super) theme: Theme,
    pub(super) preview: Option<Theme>,
    pub(super) picker: crate::picker::Picker,
    pub(super) theme_error: Option<&'static str>,
    pub(super) diagrams: Option<alloc::sync::Arc<crate::Diagrams>>,
    pub(super) prior_files: Option<(String, String, bool)>,
    pub(super) welcome: bool,
    pub(super) selection: crate::selection::Selection,
    pub(super) old: String,
    pub(super) new: String,
    pub(super) focus: Action,
    pub(super) pressed: Option<Action>,
    pub(super) hover: Option<Action>,
    pub(super) confirmed: bool,
    pub(super) hidden: bool,
    pub(super) lines: Vec<String>,
    pub(super) top: usize,
    pub(super) left: usize,
    pub(super) width: i32,
    pub(super) height: i32,
}

impl Controls {
    pub(super) fn initial() -> Self {
        Self {
            modal:None,editor:None,
            theme:Theme::NAVY,
            preview:None,
            picker:crate::picker::Picker::new(Theme::NAVY),
            theme_error:None,
            diagrams: None,
            prior_files:None,
            welcome:true,
            selection:crate::selection::Selection::none(),
            old: String::new(),
            new: String::new(),
            focus: Action::Old,
            pressed: None,
            hover: None,
            confirmed: false,
            hidden: false,
            lines: alloc::vec!["旧版と新版の BPMN を選択するかドロップしてください。2件は受け取った順に仮指定し、入替できます。".into()],
            top: 0,
            left: 0,
            width: 0,
            height: 0,
        }
    }

    pub(crate) fn editing(&self) -> bool {
        self.editor.as_ref().is_some_and(|e| e.active)
    }
    pub(crate) fn drawing(&mut self) -> Option<&mut crate::editor::Editor> {
        if self.modal.is_some() || self.preview.is_some() {
            return None;
        }
        self.editor.as_mut().filter(|e| e.active)
    }

    pub(crate) fn finish_store_setting(&mut self, mut prompt: crate::modal::Modal, action: Action) {
        let (Some(field), Some(id)) = (prompt.setting, prompt.store_id.as_ref()) else {
            return;
        };
        let Some(e) = self.drawing() else {
            return;
        };
        if !e.available(crate::tool::Tool::ManageStores) {
            return;
        }
        if action == Action::Accept {
            let field = field.field(prompt.value(), prompt.choice);
            e.notice = "";
            if !e.apply(crate::Drawing::Edit(flow_domain::Edit::SetStoreAttribute {
                id,
                field,
            })) {
                let reason = core::mem::take(&mut e.notice);
                prompt.message = if let flow_domain::StoreField::Capacity(Some(text)) = field
                    && flow_domain::StoreAttributes::integer(text).is_none()
                {
                    e.text().integer_hint.into()
                } else {
                    reason.into()
                };
                self.focus = if prompt.choosing_boolean() {
                    Action::Accept
                } else {
                    Action::Field
                };
                self.modal = Some(prompt);
                return;
            }
        }
        let Some(mut list) = crate::modal::Modal::store_manager(e, prompt.previous) else {
            return;
        };
        if let Some(p) = list.stores.as_mut() {
            p.restore(id);
        }
        self.modal = Some(list);
        self.focus = Action::StoreSetting(field);
    }

    pub(super) fn visibility(&self) -> LayoutVisibility {
        if self.hidden {
            LayoutVisibility::Hidden
        } else {
            LayoutVisibility::Visible
        }
    }

    fn present_language(&mut self, result: Result<crate::Language, &'static str>) {
        let Some(e) = self.editor.as_mut() else {
            return;
        };
        match result {
            Ok(lang) => {
                e.set_language(lang);
                if self
                    .modal
                    .as_ref()
                    .is_some_and(crate::modal::Modal::is_language)
                    && let Some(modal) = self.modal.take()
                {
                    self.focus = modal.previous;
                }
            }
            Err(reason) => {
                if let Some(modal) = self.modal.as_mut().filter(|m| m.is_language()) {
                    modal.message = reason.into();
                } else {
                    e.notice = reason;
                }
            }
        }
    }

    pub(super) fn present(&mut self, message: crate::Presentation) {
        match message {
            crate::Presentation::Language(result) => self.present_language(result),
            crate::Presentation::Grid(result) => {
                if let Some(e) = self.editor.as_mut() {
                    e.present_grid(result);
                }
            }
            crate::Presentation::Theme(Ok(theme)) => {
                self.theme = theme;
                if let Some(e) = self.editor.as_mut()
                    && self.theme_error == Some(e.notice)
                {
                    e.notice = "";
                }
                self.theme_error = None;
                self.close_theme();
            }
            crate::Presentation::Theme(Err(reason)) => {
                self.theme_error = Some(reason);
                if self.preview.is_none()
                    && let Some(e) = self.editor.as_mut()
                {
                    e.notice = reason;
                }
            }
            crate::Presentation::Message(text) => self.show(&text),
            crate::Presentation::Review(text, diagrams) => {
                self.show(&text);
                if let Some(section) = self.lines.iter().position(String::is_empty) {
                    self.lines.rotate_left(section + 1);
                    self.lines.pop();
                    let boundary = self.lines.len() - section;
                    self.lines.insert(boundary, String::new());
                }
                self.selection = crate::selection::Selection::from_sections(&self.lines);
                self.diagrams = Some(diagrams);
            }
        }
    }

    pub(super) const TOOL_BOTTOM: i32 = 106;
    pub(super) const LINE_HEIGHT: i32 = 22;
    pub(super) const STATUS_HEIGHT: i32 = 28;

    pub(super) fn report_bounds(&self) -> [i32; 4] {
        let top = Self::TOOL_BOTTOM + self.diagram_height() + 6;
        [
            170,
            top,
            (self.width - 218).max(1),
            (self.height - top - Self::STATUS_HEIGHT - 4).max(1),
        ]
    }

    pub(super) fn diagram_height(&self) -> i32 {
        match &self.diagrams {
            None => 0,
            Some(data) if !data.has_content() => 0,
            Some(data) if data.limited => 64,
            Some(_) => ((self.height - Self::TOOL_BOTTOM - Self::STATUS_HEIGHT) / 2)
                .clamp(80, 380)
                .min((self.height - Self::TOOL_BOTTOM - 184).max(0)),
        }
    }

    pub(super) fn show(&mut self, text: &str) {
        self.selection = crate::selection::Selection::none();
        self.welcome = false;
        if matches!(self.focus, Action::Previous | Action::Next) {
            self.focus = Action::Compare;
        }
        self.diagrams = None;
        self.lines = text.lines().map(ToString::to_string).collect();
        self.top = 0;
        self.left = 0;
    }

    pub(super) fn scroll(&mut self, delta: isize) {
        let bar = crate::scroll_bar::ScrollBar::for_state(self);
        self.top = self.top.saturating_add_signed(delta).min(bar.last());
    }

    pub(super) fn text(&self) -> &'static crate::canvas_text::CanvasText {
        self.editor.as_ref().filter(|e| e.active).map_or(
            crate::language::Language::Ja.text(),
            crate::editor::Editor::text,
        )
    }
    pub(super) fn actions(&self) -> &'static [Action] {
        if let Some(modal) = &self.modal {
            return modal.actions();
        }
        if self.preview.is_some() {
            &Action::PICKER
        } else if let Some(e) = self.editor.as_ref().filter(|e| e.active && e.library.open) {
            e.library.actions()
        } else if let Some(e) = self.editor.as_ref().filter(|e| e.active) {
            e.editor_actions()
        } else {
            self.review_actions()
        }
    }

    pub(super) fn review_actions(&self) -> &'static [Action] {
        if self.welcome {
            &Action::ALL[..9]
        } else if self.selection.count() == 0 {
            &Action::ALL[..11]
        } else {
            &Action::ALL
        }
    }

    pub(super) fn enabled(&self, action: Action) -> bool {
        if !self.actions().contains(&action) {
            return false;
        }
        self.available(action)
    }

    pub(crate) fn stores(&self) -> Option<&crate::store_picker::StorePicker> {
        self.modal.as_ref()?.stores.as_ref()
    }

    pub(crate) fn panel(&self) -> Option<&crate::parameter_panel::ParameterPanel> {
        self.modal.as_ref()?.panel()
    }
    pub(crate) fn cursor(&self) -> Option<&crate::list_cursor::ListCursor> {
        if let Some(p) = self.modal.as_ref()?.object_list() {
            return Some(&p.cursor);
        }
        if let Some(p) = self.modal.as_ref()?.target_list() {
            return Some(p.cursor());
        }
        self.panel()
            .map(|p| p.cursor())
            .or_else(|| self.stores().map(|p| &p.cursor))
    }
    pub(crate) fn list_row(
        &self,
        row: usize,
    ) -> Option<(alloc::string::String, alloc::string::String)> {
        if let Some(p) = self.modal.as_ref()?.object_list() {
            p.row(row, self.text())
        } else if let Some(p) = self.panel() {
            p.row(row, self.text())
        } else {
            if let Some(p) = self.modal.as_ref()?.target_list() {
                return p.row(row);
            }
            self.stores()?.row(row, self.text().unset)
        }
    }
    pub(crate) fn properties_label(&self) -> &'static str {
        if self.panel().is_some_and(|p| p.properties) {
            self.text().io
        } else {
            self.text().io_properties
        }
    }
    pub(super) fn available(&self, action: Action) -> bool {
        if let Action::Set(b) = action {
            return self.set_available(b);
        }
        if action == Action::IoLocate {
            return self
                .panel()
                .and_then(|p| p.links.as_ref()?.located())
                .is_some();
        }
        if action == Action::IoDelete {
            return self
                .panel()
                .and_then(|p| p.details.as_ref())
                .is_some_and(|d| d.protected.is_none());
        }
        if matches!(action, Action::IoLinks | Action::IoDetails) {
            return self
                .panel()
                .is_some_and(|p| p.links.is_none() && p.details.is_none() && p.cursor().len() > 0);
        }
        if action == Action::Accept
            && let Some(p) = self.panel()
        {
            return p
                .sets
                .as_ref()
                .map_or_else(|| p.reason().is_none(), crate::set_panel::SetPanel::accept);
        }
        if matches!(action, Action::ListRow(_) | Action::ListPage(_)) {
            return self.cursor().is_some_and(|c| c.enabled(action));
        }
        if action == Action::StoreDelete {
            return self.stores().is_some_and(|p| p.enabled(action));
        }
        self.workspace_available(action)
    }
    fn workspace_available(&self, action: Action) -> bool {
        if self.prior_files.is_some()
            && matches!(
                action,
                Action::Old | Action::New | Action::Origin | Action::Swap
            )
        {
            return false;
        }
        if self.preview.is_some() && self.actions().contains(&action) {
            return self.picker.available(action);
        }
        if let Action::Draw(tool) = action {
            self.editor.as_ref().is_some_and(|e| e.available(tool))
        } else if action == Action::Previous {
            self.selection.number() > 1
        } else if action == Action::Next {
            self.selection.number() < self.selection.count()
        } else {
            true
        }
    }

    pub(crate) fn tab(&mut self) {
        let actions = self.actions();
        let step = if winsafe::GetKeyState(co::VK::SHIFT).0 {
            actions.len() - 1
        } else {
            1
        };
        if let Some(i) = actions.iter().position(|a| *a == self.focus) {
            for distance in 1..=actions.len() {
                let next = actions[(i + step * distance) % actions.len()];
                if self.enabled(next) {
                    self.focus = next;
                    break;
                }
            }
        }
    }

    pub(super) fn is_pressed(&self, action: Action) -> bool {
        self.pressed == Some(action) && self.hover == Some(action)
    }

    pub(crate) fn field_bounds(&self) -> [i32; 4] {
        let [x, y, w, h] = Action::Field.bounds(self.width, self.height);
        let extra = if self.modal.as_ref().is_some_and(|m| m.multiline()) {
            crate::input::Input::EXTRA
        } else {
            0
        };
        [x, y - extra, w, h + extra]
    }
    pub(super) fn hit(&self, x: i32, y: i32) -> Option<Action> {
        if self.modal.as_ref().is_some_and(|m| m.multiline()) {
            let [l, t, w, h] = self.field_bounds();
            if (l..l + w).contains(&x) && (t..t + h).contains(&y) {
                return Some(Action::Field);
            }
        }
        Action::hits(self.actions(), self.width, self.height, (x, y)).find(|a| {
            if let Action::Draw(tool) = a {
                return self.editor.as_ref().is_none_or(|e| e.visible(*tool));
            }
            true
        })
    }

    pub(super) fn press(&mut self, x: i32, y: i32) -> bool {
        self.hover = self.hit(x, y).filter(|a| self.enabled(*a));
        self.pressed = self.hover;
        self.pressed.is_some()
    }

    pub(super) fn release(&mut self, x: i32, y: i32) -> Option<Action> {
        self.hover = self.hit(x, y);
        self.pressed
            .take()
            .filter(|a| Some(*a) == self.hover && self.enabled(*a))
    }

    pub(super) fn key(&mut self, key: co::VK) -> Option<Action> {
        if self.preview.is_some() {
            return self.picker_key(key);
        }
        if key == co::VK::ESCAPE {
            self.pressed = None;
        }
        let focus = self.focus;
        if key != co::VK::TAB
            && let Some(editor) = self.drawing()
            && (editor.library.open || editor.guides.open)
        {
            if editor.guides.open {
                let action = editor.guide_key(key, focus);
                self.focus = editor.guide_focus();
                return action;
            }
            let action = editor.book_key(key, focus);
            self.focus = editor.book_focus();
            return action;
        }
        if self.editing() && key != co::VK::TAB {
            if key == co::VK::RETURN || key == co::VK::SPACE {
                return Some(self.focus);
            }
            let size = (self.width, self.height);
            self.focus = Action::Draw(crate::tool::Tool::Canvas);
            return self.drawing()?.key(key, size).map(Action::Draw);
        }
        if key == co::VK::F8 && self.selection.count() > 0 {
            return Some(if winsafe::GetKeyState(co::VK::SHIFT).0 {
                Action::Previous
            } else {
                Action::Next
            });
        }
        if key == co::VK::TAB {
            self.tab();
        } else if key == co::VK::RETURN || key == co::VK::SPACE {
            return Some(self.focus);
        } else if key == co::VK::ESCAPE {
            return Some(Action::Cancel);
        } else {
            self.navigate(key)
        }
        None
    }

    fn navigate(&mut self, key: co::VK) {
        if key == co::VK::UP {
            self.scroll(-1)
        } else if key == co::VK::DOWN {
            self.scroll(1)
        } else if key == co::VK::PRIOR {
            self.scroll(-(crate::scroll_bar::ScrollBar::for_state(self).page() as isize))
        } else if key == co::VK::NEXT {
            self.scroll(crate::scroll_bar::ScrollBar::for_state(self).page() as isize)
        } else if key == co::VK::LEFT {
            self.left = self.left.saturating_sub(8)
        } else if key == co::VK::RIGHT {
            self.left = self.left.saturating_add(8).min(
                self.lines
                    .iter()
                    .map(|line| line.chars().count())
                    .max()
                    .unwrap_or(0)
                    .saturating_sub(12),
            )
        } else if key == co::VK::HOME {
            self.top = 0;
            self.left = 0
        }
    }

    pub(super) fn activate(&mut self, action: Action, path: Option<String>) -> Option<Intent> {
        if !self.enabled(action) {
            return None;
        }
        self.focus = action;
        match action {
            Action::Resume => return self.resume(),
            Action::ClearSearch => {
                self.search("");
                return None;
            }
            Action::Draw(_)
            | Action::IoTab(_)
            | Action::Set(_)
            | Action::AddReference
            | Action::IoLocate
            | Action::IoLinks
            | Action::IoDelete
            | Action::Properties
            | Action::IoDetails
            | Action::ListRow(_)
            | Action::ListPage(_)
            | Action::StoreDelete
            | Action::StoreSetting(_)
            | Action::BooleanChoice(_)
            | Action::Keep
            | Action::Dismiss
            | Action::Accept
            | Action::Field => return None,
            Action::Themes
            | Action::Search
            | Action::Base(_)
            | Action::Accent(_)
            | Action::Reset
            | Action::PageBack
            | Action::PageNext
            | Action::Apply
            | Action::Back => return self.pick(action),
            Action::Old => self.old = path?,
            Action::New => self.new = path?,
            Action::Swap => core::mem::swap(&mut self.old, &mut self.new),
            Action::Origin => return self.toggle_origin(),
            Action::Compare => return self.compare(),
            Action::Cancel => return Some(Intent::Cancel),
            Action::Filter => {
                self.hidden = !self.hidden;
                return Some(Intent::Redisplay(self.visibility()));
            }
            Action::Previous | Action::Next => {
                self.jump(action);
                return None;
            }
            Action::Up | Action::Down => {
                self.scroll(if action == Action::Up { -5 } else { 5 });
                return None;
            }
        }
        self.clear_comparison()
    }
    fn toggle_origin(&mut self) -> Option<Intent> {
        self.confirmed = !self.confirmed;
        if self.confirmed {
            None
        } else {
            self.clear_comparison()
        }
    }
    fn clear_comparison(&mut self) -> Option<Intent> {
        self.confirmed = false;
        self.show("新旧のファイルと由来を確認して「比較する」を押してください。");
        Some(Intent::Clear)
    }

    fn resume(&mut self) -> Option<Intent> {
        if let Some(files) = self.prior_files.take() {
            (self.old, self.new, self.confirmed) = files;
            self.show("旧版と新版の BPMN を選択してください。");
            let editor = self.editor.as_mut()?;
            editor.active = true;
            self.focus = editor.book_focus();
            return Some(Intent::Clear);
        }
        self.editor.as_mut()?.active = true;
        self.focus = Action::Draw(crate::tool::Tool::Canvas);
        None
    }
    fn jump(&mut self, action: Action) {
        let delta = if action == Action::Previous { -1 } else { 1 };
        self.top = self.selection.jump(delta);
        if !self.enabled(action) {
            self.focus = if delta < 0 {
                Action::Next
            } else {
                Action::Previous
            };
        }
        self.left = 0;
        self.scroll(0);
    }

    pub(super) fn dropped(&mut self, paths: Vec<String>, side: Option<Action>) -> Option<Intent> {
        if self.editing() || self.prior_files.is_some() {
            return None;
        }
        if self.modal.is_some() || self.preview.is_some() {
            return None;
        }
        match paths.as_slice() {
            [old, new] => {
                self.old = old.clone();
                let intent = self.activate(Action::New, Some(new.clone()));
                self.show("受け取った順に仮指定しました。旧版と新版を確認し、逆なら ⇄ で入れ替えてください。");
                intent
            }
            [path] => {
                let action = if side == Some(Action::Old) || side == Some(Action::New) {
                    side?
                } else if self.old.is_empty() {
                    Action::Old
                } else if self.new.is_empty() {
                    Action::New
                } else {
                    return self.drop_error("差し替える側のファイル欄にドロップしてください。");
                };
                self.activate(action, Some(path.clone()))
            }
            [] | [_, _, _, ..] => self.drop_error("1 件または 2 件のファイルを指定してください。"),
        }
    }

    fn drop_error(&mut self, text: &str) -> Option<Intent> {
        self.show(text);
        Some(Intent::Clear)
    }

    pub(crate) fn compare_versions(&mut self) -> Option<Intent> {
        let e = self.editor.as_ref()?;
        let item = e.library.chosen(&e.sheet)?;
        let current = alloc::format!(
            "業務 {:04}　第{}版",
            item.id().number(),
            item.revision().number()
        );
        if self.prior_files.is_none() {
            self.prior_files = Some((self.old.clone(), self.new.clone(), self.confirmed));
        }
        let pair = if let Some(v) = e.library.selected_version(&e.sheet) {
            self.old = alloc::format!("業務 {:04}　第{}版", item.id().number(), v.id().number());
            self.new = current;
            (v.process().clone(), item.current().clone())
        } else {
            let draft = item.draft()?;
            self.old = current;
            self.new = alloc::format!("業務 {:04}　保存した下書き", item.id().number());
            (item.current().clone(), draft.clone())
        };

        self.confirmed = true;
        self.hidden = false;
        self.focus = Action::Resume;
        Some(Intent::Versions(alloc::boxed::Box::new(pair)))
    }
    fn compare(&mut self) -> Option<Intent> {
        if self.prior_files.is_some() {
            return self.compare_versions();
        }
        if self.old.is_empty() || self.new.is_empty() {
            self.show("旧版と新版を両方選んでください。");
        } else if !self.confirmed {
            self.show("同じ由来の版であることを確認してください。");
        } else {
            return Some(Intent::Compare {
                old: self.old.clone(),
                new: self.new.clone(),
            });
        }
        None
    }
}

#[test]
fn theme_preview_preserves_review_and_escape_only_cancels_preview() {
    let mut s = Controls::initial();
    s.show("review");
    s.confirmed = true;
    s.hidden = true;
    s.selection = crate::selection::Selection::from_sections(&alloc::vec![
        "one".into(),
        "".into(),
        "two".into(),
        "".into()
    ]);
    s.activate(Action::Next, None);
    choose_theme_by_key(&mut s);
    assert!(!s.enabled(Action::Previous));
    assert!(
        s.dropped(alloc::vec!["x".into(), "y".into()], None)
            .is_none()
    );
    assert!(s.key(co::VK::ESCAPE) == Some(Action::Back));
    s.activate(Action::Back, None);
    check_review(&s);
}

#[cfg(test)]
fn choose_theme_by_key(s: &mut Controls) {
    assert!(s.activate(Action::Themes, None).is_none());
    assert!(s.focus == Action::Base(0));
    assert!(s.key(co::VK::F8).is_none());
    s.key(co::VK::DOWN);
    assert!(s.focus == Action::Base(2));
    assert_eq!(s.preview, Some(Theme::NAVY.with_base(2)));
    let select = s.key(co::VK::RETURN);
    assert!(select == Some(Action::Base(2)));
    s.activate(s.focus, None);
    assert_eq!(s.preview, Some(Theme::NAVY.with_base(2)));
}

#[cfg(test)]
fn check_review(s: &Controls) {
    assert!(s.focus == Action::Themes && s.enabled(Action::Previous));
    assert!(s.confirmed && s.hidden && s.old.is_empty());
    assert_eq!(s.lines, ["review"]);
    assert_eq!(s.selection.number(), 2);
    assert_eq!(s.theme, Theme::NAVY);
    assert_eq!(s.preview, None);
}

#[test]
fn theme_pointer_and_apply_cover_all_presets() {
    fn click(s: &mut Controls, a: Action) {
        let [x, y, w, h] = a.bounds(s.width, s.height);
        assert!(x >= 0 && y >= 0 && x + w <= s.width && y + h <= s.height);
        assert!(s.press(x, y));
        assert!(s.release(x + w - 1, y + h - 1) == Some(a));
        if a == Action::Apply {
            let intent = s.activate(a, None);
            assert!(matches!(intent, Some(Intent::SaveTheme(_))));
            if let Some(Intent::SaveTheme(value)) = intent {
                s.present(crate::Presentation::Theme(Ok(value)));
            }
        } else {
            assert!(s.activate(a, None).is_none());
        }
    }
    let mut s = Controls::initial();
    s.width = 680;
    s.height = 530;
    for base in 0..crate::theme::COUNT {
        for accent in 0..6 {
            click(&mut s, Action::Themes);
            while s.picker.base(0).is_some_and(|i| i > base) {
                click(&mut s, Action::PageBack);
            }
            while s
                .picker
                .base(0)
                .is_some_and(|i| i + crate::picker::PAGE <= base)
            {
                click(&mut s, Action::PageNext);
            }
            for a in [
                Action::Base(base % crate::picker::PAGE),
                Action::Accent(accent),
                Action::Apply,
            ] {
                click(&mut s, a);
            }
            assert_eq!(s.theme, Theme::NAVY.with_base(base).with_accent(accent));
            assert!(s.welcome && s.preview.is_none());
        }
    }
    s.activate(Action::Themes, None);
    s.activate(Action::Reset, None);
    click(&mut s, Action::Apply);
    assert_eq!(s.theme, Theme::NAVY);
}

#[test]
fn changing_input_clears_confirmation_and_invalidates_report() {
    let mut state = Controls::initial();
    assert!(matches!(
        state.activate(Action::Old, Some("a".into())),
        Some(Intent::Clear)
    ));
    state.activate(Action::New, Some("b".into()));
    assert!(state.activate(Action::Compare, None).is_none());
    state.activate(Action::Origin, None);
    assert!(
        matches!(state.activate(Action::Compare,None),Some(Intent::Compare{old,new}) if old=="a" && new=="b")
    );
}

#[test]
fn picker_cancel_preserves_confirmation_but_swap_invalidates_it() {
    let mut state = Controls::initial();
    state.activate(Action::Old, Some("a".into()));
    state.activate(Action::New, Some("b".into()));
    state.activate(Action::Origin, None);
    assert!(state.activate(Action::Old, None).is_none() && state.confirmed);
    assert!(matches!(
        state.activate(Action::Swap, None),
        Some(Intent::Clear)
    ));
    assert!(!state.confirmed);
    assert_eq!(state.old, "b");
    assert_eq!(state.new, "a");
}

#[test]
fn drop_assigns_in_order_without_submitting() {
    let mut state = Controls::initial();
    assert!(matches!(
        state.dropped(alloc::vec!["a".into(), "b".into()], None),
        Some(Intent::Clear)
    ));
    assert_eq!(state.old, "a");
    assert_eq!(state.new, "b");
    state.activate(Action::Origin, None);
    state.dropped(alloc::vec!["c".into()], Some(Action::Old));
    assert_eq!(state.old, "c");
    assert!(!state.confirmed);
    state.dropped(alloc::vec!["x".into(), "y".into(), "z".into()], None);
    assert_eq!((state.old.as_str(), state.new.as_str()), ("c", "b"));
}

#[test]
fn pointer_release_requires_matching_visible_press() {
    let mut state = Controls::initial();
    state.width = 1060;
    state.height = 680;
    assert!(state.release(30, 82).is_none());
    assert!(!state.press(320, 10));
    assert!(state.press(30, 82));
    assert!(state.release(210, 82).is_none());
    assert!(state.press(30, 82));
    assert!(state.release(-1, 140).is_none());
    assert!(state.press(30, 82));
    assert!(state.release(40, 88) == Some(Action::Origin));
    assert!(state.release(40, 88).is_none());
}

#[test]
fn navigation_skips_disabled_endpoints() {
    let mut state = Controls::initial();
    state.show("review");
    state.selection = crate::selection::Selection::from_sections(&alloc::vec![
        "first".into(),
        "".into(),
        "second".into(),
        "".into()
    ]);
    assert!(!state.enabled(Action::Previous) && state.enabled(Action::Next));
    state.activate(Action::Next, None);
    assert!(state.focus == Action::Previous && !state.enabled(Action::Next));
    state.activate(Action::Next, None);
    assert!(state.focus == Action::Previous);
    state.activate(Action::Previous, None);
    assert!(state.focus == Action::Next);
    state.selection =
        crate::selection::Selection::from_sections(&alloc::vec!["one".into(), "".into()]);
    assert!(!state.enabled(Action::Previous) && !state.enabled(Action::Next));
}
