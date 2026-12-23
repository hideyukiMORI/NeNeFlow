use crate::book_tool::BookTool as B;
use crate::canvas_text::CanvasText;
use crate::guide_tool::GuideTool as G;
use crate::store_setting::StoreSetting;
use crate::{action::Action, input::Input, tool::Tool};
use alloc::string::String;

pub(crate) struct Modal {
    pub(crate) setting: Option<StoreSetting>,
    pub(crate) choice: Option<bool>,
    pub(crate) store_id: Option<flow_domain::ElementId>,
    pub(crate) object: Option<crate::object_panel::ObjectPanel>,
    pub(crate) parameters: Option<crate::parameter_panel::ParameterPanel>,
    pub(crate) targets: Option<crate::target_picker::TargetPicker>,
    pub(crate) stores: Option<crate::store_picker::StorePicker>,
    pub(crate) result: Option<String>,
    pub(crate) tool: Option<Tool>,
    pub(crate) title: &'static str,
    pub(crate) message: String,
    pub(crate) input: Option<Input>,
    pub(crate) previous: Action,
}
impl Modal {
    pub(crate) const INPUT: [Action; 3] = [Action::Field, Action::Dismiss, Action::Accept];
    pub(crate) const UNSAVED: [Action; 3] = [Action::Dismiss, Action::Keep, Action::Accept];
    pub(crate) fn unsaved(&self) -> bool {
        self.input.is_none() && matches!(self.tool, None | Some(Tool::New | Tool::Open))
    }
    pub(crate) const CONFIRM: [Action; 2] = [Action::Dismiss, Action::Accept];
    pub(crate) fn target_list(&self) -> Option<&crate::target_picker::TargetPicker> {
        self.targets
            .as_ref()
            .filter(|p| !p.confirming() && self.input.is_none())
    }
    pub(crate) fn choice_cursor(&mut self) -> Option<&mut crate::list_cursor::ListCursor> {
        if let Some(p) = &mut self.stores {
            return Some(&mut p.cursor);
        }
        self.targets
            .as_mut()
            .filter(|p| !p.confirming() && self.input.is_none())
            .map(crate::target_picker::TargetPicker::cursor_mut)
    }
    pub(crate) fn actions(&self) -> &'static [Action] {
        if self.target_list().is_some() {
            return &crate::store_picker::StorePicker::ACTIONS;
        }
        if self.object_list().is_some() {
            &crate::object_panel::ObjectPanel::ACTIONS
        } else if let Some(p) = self.panel() {
            p.actions()
        } else if let Some(p) = &self.stores {
            if p.managing() {
                &crate::store_picker::StorePicker::MANAGEMENT
            } else {
                &crate::store_picker::StorePicker::ACTIONS
            }
        } else if self.choosing_boolean() {
            &StoreSetting::OPTIONS
        } else if self.is_language() {
            &crate::language::Language::ACTIONS
        } else if self.input.is_some() {
            &Self::INPUT
        } else if self.unsaved() {
            &Self::UNSAVED
        } else {
            &Self::CONFIRM
        }
    }
    pub(crate) fn panel(&self) -> Option<&crate::parameter_panel::ParameterPanel> {
        if self.input.is_some() {
            return None;
        }
        self.parameters
            .as_ref()
            .filter(|p| !p.confirming() && p.prompt().is_none())
    }
    pub(crate) fn definition(e: &crate::editor::Editor, previous: Action) -> Option<Self> {
        let panel = crate::object_panel::ObjectPanel::new(e)?;
        let mut m = Self::edit(
            Tool::Definition,
            e.text().object_title,
            String::new(),
            previous,
        );
        m.input = None;
        m.message = panel.heading(e.text());
        m.object = Some(panel);
        Some(m)
    }
    pub(crate) fn object_list(&self) -> Option<&crate::object_panel::ObjectPanel> {
        self.object.as_ref().filter(|p| p.browsing())
    }
    pub(crate) fn parameter_list(e: &crate::editor::Editor, previous: Action) -> Option<Self> {
        let panel = crate::parameter_panel::ParameterPanel::new(e)?;
        let mut modal = Self::edit(
            Tool::Parameters,
            e.parameter_title(),
            String::new(),
            previous,
        );
        modal.input = None;
        modal.message = panel.heading().into();
        modal.parameters = Some(panel);
        Some(modal)
    }
    pub(crate) fn dismiss_label(&self, t: &CanvasText) -> &'static str {
        if let Some(p) = self.panel() {
            if !p.replacing() && (p.links.is_some() || p.details.is_some() || p.sets.is_some()) {
                t.io_back
            } else {
                t.io_close
            }
        } else {
            t.cancel
        }
    }
    pub(crate) fn store_list(e: &crate::editor::Editor, previous: Action) -> Option<Self> {
        Some(Self {
            setting: None,
            choice: None,
            store_id: None,
            object: None,
            parameters: None,
            targets: None,
            stores: Some(crate::store_picker::StorePicker::new(e)?),
            result: None,
            tool: Some(Tool::StoreTarget),
            title: e.text().store_target,
            message: e.selected.as_ref()?.as_str().into(),
            input: None,
            previous,
        })
    }
    pub(crate) fn store_manager(e: &crate::editor::Editor, previous: Action) -> Option<Self> {
        Some(Self {
            setting: None,
            choice: None,
            store_id: None,
            object: None,
            parameters: None,
            targets: None,
            stores: Some(crate::store_picker::StorePicker::management(e)?),
            result: None,
            tool: Some(Tool::ManageStores),
            title: e.text().stores,
            message: String::new(),
            input: None,
            previous,
        })
    }
    pub(crate) fn store_prompt(&self, action: Action, t: &CanvasText) -> Option<Self> {
        let p = self.stores.as_ref()?;
        if !p.managing() {
            return None;
        }
        let item = p.chosen_store()?;
        let crate::store_entry::StoreEntry {
            id,
            name,
            count,
            attributes,
        } = item;
        let mut next = if let Action::StoreSetting(field) = action {
            let mut prompt = Self::edit(
                Tool::ManageStores,
                field.label(attributes, t),
                field.value(attributes).unwrap_or("").into(),
                self.previous,
            );
            prompt.setting = Some(field);
            prompt.choice = attributes.unlimited;
            prompt.message = alloc::format!("ID   {}", id.as_str());
            if prompt.choosing_boolean() {
                prompt.input = None;
            }
            prompt
        } else if action == Action::Accept {
            let mut rename = Self::edit(
                Tool::ManageStores,
                t.store_rename,
                name.clone().unwrap_or_default(),
                self.previous,
            );
            rename.message =
                alloc::format!("{} {}    ·    ID   {}", t.store_usage, count, id.as_str());
            rename
        } else if action == Action::StoreDelete && p.enabled(action) {
            let message = alloc::format!(
                "ID   {}\n{}",
                id.as_str(),
                name.as_deref().unwrap_or(t.unset)
            );
            Self::confirm(self.tool, message, self.previous, t)
        } else {
            return None;
        };
        next.store_id = Some(id.clone());
        Some(next)
    }
    pub(crate) fn value(&self) -> Option<&str> {
        self.stores
            .as_ref()
            .map(crate::store_picker::StorePicker::value)
            .or_else(|| self.input.as_ref().map(|i| i.text.as_str()))
    }
    pub(crate) fn edit(tool: Tool, title: &'static str, value: String, previous: Action) -> Self {
        Self {
            setting: None,
            choice: None,
            store_id: None,
            object: None,
            parameters: None,
            targets: None,
            stores: None,
            result: None,
            tool: Some(tool),
            title,
            message: String::new(),
            input: Some(Input::new(value)),
            previous,
        }
    }
    pub(crate) fn languages(previous: Action) -> Self {
        Self {
            setting: None,
            choice: None,
            store_id: None,
            object: None,
            parameters: None,
            targets: None,
            stores: None,
            result: None,
            tool: Some(Tool::Language),
            title: "表示言語  /  Language     ·     作図プレビュー  /  Canvas preview",
            message: String::new(),
            input: None,
            previous,
        }
    }
    pub(crate) fn is_language(&self) -> bool {
        self.tool == Some(Tool::Language)
    }
    pub(crate) fn confirm(
        tool: Option<Tool>,
        message: String,
        previous: Action,
        t: &CanvasText,
    ) -> Self {
        let title = if tool == Some(Tool::Book(B::Backup)) {
            "台帳のバックアップ"
        } else if tool == Some(Tool::Book(B::Recover)) {
            "バックアップから復元"
        } else if matches!(tool, Some(Tool::Guide(_))) {
            "担当・手順書の確認"
        } else if tool == Some(Tool::Book(B::Restore)) {
            "旧版の復元"
        } else if tool == Some(Tool::JoinLink) {
            t.pair_join
        } else if tool == Some(Tool::ManageStores) {
            t.remove_store
        } else if tool == Some(Tool::Delete) {
            t.delete_title
        } else {
            t.unsaved
        };
        Self {
            store_id: None,
            setting: None,
            choice: None,
            object: None,
            parameters: None,
            targets: None,
            stores: None,
            result: None,
            tool,
            title,
            message,
            input: None,
            previous,
        }
    }
    pub(crate) fn parameter_prompt(&self) -> Option<crate::parameter_prompt::ParameterPrompt> {
        if self.object.as_ref().is_some_and(|p| p.choosing()) {
            return Some(crate::parameter_prompt::ParameterPrompt::Collection);
        }
        self.parameters.as_ref()?.prompt()
    }
    pub(crate) fn choice_label(&self, value: Option<bool>, t: &CanvasText) -> &'static str {
        if self.parameter_prompt() == Some(crate::parameter_prompt::ParameterPrompt::Collection) {
            crate::parameter_details::ParameterDetails::collection_label(value, t)
        } else {
            StoreSetting::choice_label(value, t)
        }
    }
    pub(crate) fn choosing_boolean(&self) -> bool {
        self.setting == Some(StoreSetting::Unlimited)
            || self.parameter_prompt() == Some(crate::parameter_prompt::ParameterPrompt::Collection)
    }
    pub(crate) fn choice_key(&self, key: winsafe::co::VK) -> Option<Action> {
        use winsafe::co::VK;
        if !self.choosing_boolean() {
            return None;
        }
        let index = StoreSetting::choice_index(self.choice);
        let next = if key == VK::UP {
            (index - 1).max(0)
        } else if key == VK::DOWN {
            (index + 1).min(2)
        } else {
            return None;
        };
        Some(StoreSetting::OPTIONS[next as usize])
    }
    pub(crate) fn insert_break(&mut self) -> bool {
        if let Some(input) = self.input.as_mut().filter(|i| i.multiline) {
            input.replace("\n");
            return true;
        }
        false
    }
    pub(crate) fn multiline(&self) -> bool {
        self.input.as_ref().is_some_and(|i| i.multiline)
    }
    pub(crate) fn feedback<'a>(&'a self, t: &'a CanvasText) -> &'a str {
        if self.input.as_ref().is_some_and(|i| i.overflow) {
            t.input_limit
        } else if self.multiline() && self.message.is_empty() {
            t.note_keys
        } else {
            &self.message
        }
    }
    pub(crate) fn keep_input(&mut self) -> bool {
        self.input.as_ref().is_some_and(|i| i.overflow) || self.advance_check()
    }
    pub(crate) fn advance_check(&mut self) -> bool {
        if self.tool != Some(Tool::Book(B::Record)) || self.result.is_some() {
            return false;
        }
        let Some(field) = &self.input else {
            return false;
        };
        if !flow_domain::CheckRecord::valid_result(&field.text) {
            self.message = "確認結果を1〜120文字で入力してください".into();
            return true;
        }
        self.result = Some(field.text.clone());
        self.title = "次回予定　2 / 2（YYYY-MM-DD）";
        self.message = "明日以降の日付を入力。空欄で予定なし".into();
        self.input = Some(Input::new(String::new()));
        true
    }
    pub(crate) fn accept_label(&self, t: &CanvasText) -> &'static str {
        if let Some(p) = &self.object {
            return if p.browsing() { t.edit } else { t.accept };
        }
        if self.tool == Some(Tool::Book(B::Record)) {
            if self.result.is_some() {
                "記録する"
            } else {
                "次へ"
            }
        } else if self.tool == Some(Tool::Book(B::Backup)) {
            "保存先を選択"
        } else if self.tool == Some(Tool::Book(B::Recover)) {
            "復元元を選択"
        } else {
            self.edit_label(t)
        }
    }
    fn edit_label(&self, t: &CanvasText) -> &'static str {
        if let Some(s) = self.parameters.as_ref().and_then(|p| p.sets.as_ref()) {
            return s.accept_label(t);
        }
        if self.parameter_prompt() == Some(crate::parameter_prompt::ParameterPrompt::Remove) {
            t.delete
        } else if self.panel().is_some_and(|p| p.details.is_some()) {
            t.edit
        } else if let Some(links) = self.parameters.as_ref().and_then(|p| p.links.as_ref()) {
            if links.replacing() {
                t.io_reconnect
            } else if links.candidates {
                t.connect
            } else {
                t.io_unlink
            }
        } else if self.panel().is_some() {
            t.io_add
        } else if self.stores.as_ref().is_some_and(|p| p.managing()) {
            t.store_rename
        } else if self.input.is_some()
            || self.targets.is_some()
            || self.stores.is_some()
            || self.choosing_boolean()
        {
            t.accept
        } else {
            self.confirm_label(t)
        }
    }
    fn confirm_label(&self, t: &CanvasText) -> &'static str {
        if self.tool == Some(Tool::Guide(G::Transfer)) {
            "引き継ぐ"
        } else if self.tool == Some(Tool::Guide(G::Dismiss)) {
            "不要とする"
        } else if self.tool == Some(Tool::Guide(G::Detach)) {
            "解除"
        } else if self.tool == Some(Tool::Book(B::Restore)) {
            "復元"
        } else if self.tool == Some(Tool::JoinLink) {
            t.accept
        } else if matches!(self.tool, Some(Tool::Delete | Tool::ManageStores)) {
            t.delete
        } else {
            t.discard
        }
    }
    pub(crate) fn frame(w: i32, h: i32) -> [i32; 4] {
        let [x, y, width, height] = Tool::Canvas.bounds(w, h);
        [
            (x + (width - 480) / 2).clamp(8, (w - 488).max(8)),
            y + (height - 156) / 2,
            480,
            156,
        ]
    }
}

#[test]
fn localized_modal_preserves_input_on_utf8_overflow() -> Result<(), &'static str> {
    let mut m = Modal::edit(Tool::Name, "Name", "承認".into(), Action::Field);
    m.input.as_mut().ok_or("input")?.set(&"字".repeat(5462));
    for lang in crate::Language::ALL {
        let t = lang.text();
        assert_eq!(m.feedback(t), t.input_limit);
        assert!(m.feedback(t).contains("16 KiB"));
    }
    let input = m.input.as_mut().ok_or("input")?;
    assert_eq!(input.text, "承認");
    input.set(&"a".repeat(16384));
    assert!(!input.overflow && input.text.len() == 16384);
    assert!(m.feedback(crate::Language::En.text()).is_empty());
    Ok(())
}

#[test]
fn localized_modal_distinguishes_discard_from_delete() {
    for lang in crate::Language::ALL {
        let t = lang.text();
        let close = Modal::confirm(None, t.save_close.into(), Action::Field, t);
        assert_eq!(close.title, t.unsaved);
        assert_eq!(close.accept_label(t), t.discard);
        let delete = Modal::confirm(Some(Tool::Delete), t.delete_node.into(), Action::Field, t);
        assert_eq!(delete.title, t.delete_title);
        assert_eq!(delete.accept_label(t), t.delete);
        assert!(!delete.unsaved());
    }
}

#[test]
fn input_is_centered_on_canvas_and_blocks_background_actions() {
    let mut s = crate::controls::Controls::initial();
    s.modal = Some(Modal::edit(
        Tool::Name,
        "名称",
        "申請".into(),
        Action::Draw(Tool::Canvas),
    ));
    for w in [680, 959, 960, 1279, 1280, 1920] {
        s.width = w;
        s.height = 420;
        let [l, t, cw, ch] = Tool::Canvas.bounds(w, s.height);
        let [x, y, width, height] = Modal::frame(w, s.height);
        assert_eq!((x + width / 2, y + height / 2), (l + cw / 2, t + ch / 2));
        assert!(!s.enabled(Action::Themes));
        assert!(s.hit(32, 49).is_none());
        for a in Modal::INPUT {
            let [left, top, aw, ah] = a.bounds(w, s.height);
            assert!(left > x && top > y && left + aw < x + width && top + ah < y + height);
            assert!(s.hit(left + aw / 2, top + ah / 2) == Some(a));
        }
    }
}

#[test]
fn only_unsaved_prompts_offer_save_and_block_file_actions() {
    let mut s = crate::controls::Controls::initial();
    for tool in [Some(Tool::New), Some(Tool::Open), None] {
        s.modal = Some(Modal::confirm(
            tool,
            "変更を保存しますか？".into(),
            Action::Draw(Tool::Canvas),
            s.text(),
        ));
        assert!(s.actions() == Modal::UNSAVED);
        assert!(!s.enabled(Action::Draw(Tool::Save)));
        for a in Modal::UNSAVED {
            let [x, y, w, h] = a.bounds(s.width, s.height);
            assert!(s.hit(x + w / 2, y + h / 2) == Some(a));
        }
    }
    s.modal = Some(Modal::confirm(
        Some(Tool::Delete),
        "削除しますか？".into(),
        Action::Draw(Tool::Canvas),
        s.text(),
    ));
    assert!(!s.enabled(Action::Keep));
}

#[test]
fn maintenance_modal_requires_result_before_the_date() {
    let mut m = Modal::edit(Tool::Book(B::Record), "結果", String::new(), Action::Field);
    assert!(m.advance_check());
    assert!(m.result.is_none());
    m.input = Some(Input::new("変更なし".into()));
    assert!(m.advance_check());
    assert_eq!(m.result.as_deref(), Some("変更なし"));
    assert!(!m.advance_check());
    assert_eq!(m.accept_label(crate::Language::Ja.text()), "記録する");
}
