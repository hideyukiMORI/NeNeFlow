use super::{Drawing, Editor, String, Tool, format};
use crate::{GuideChange as Change, GuideKey, action::Action, guide_tool::GuideTool as G};
use flow_domain::Guide;
use winsafe::co::VK;
impl Editor {
    pub(crate) fn editor_actions(&self) -> &'static [Action] {
        if self.guides.open {
            &G::ACTIONS
        } else if self.sheet.published() && self.available(Tool::CallPage) {
            &Tool::PUBLISHED_CALL
        } else if self.sheet.published() && self.data_reference().is_some() {
            &Tool::PUBLISHED_DATA
        } else if self.sheet.published() {
            &Tool::PUBLISHED
        } else {
            &Tool::ACTIONS
        }
    }
    pub(crate) fn active_guide(&self) -> Option<&Guide> {
        self.sheet.version()?.guides().get(self.node()?.id())
    }
    pub(crate) fn chosen_guide(&self) -> Option<&Guide> {
        self.sheet.business()?.guide(self.guides.chosen()?)
    }
    fn guide_key_for_selection(&self) -> Option<GuideKey> {
        Some((self.sheet.version()?.id(), self.node()?.id().clone()))
    }
    pub(super) fn guide_allowed(&self, tool: G) -> bool {
        if !self.sheet.published() || self.library.open {
            return false;
        }
        if !self.guides.open {
            return tool == G::Show
                || (tool == G::Open && self.active_guide().is_some_and(|g| !g.path().is_empty()));
        }
        self.guides
            .available(&self.sheet, tool, self.node().map(|n| n.id()))
    }
    pub(crate) fn guide_focus(&self) -> Action {
        let tool = if self.guides.chosen().is_some() {
            G::Row(self.guides.index())
        } else {
            G::Back
        };
        Action::Draw(Tool::Guide(tool))
    }
    pub(crate) fn guide_key(&mut self, key: VK, focus: Action) -> Option<Action> {
        if key == VK::ESCAPE {
            return Some(Action::Draw(Tool::Guide(G::Back)));
        }
        if key == VK::RETURN || key == VK::SPACE {
            return Some(focus);
        }
        if let Some((_, step)) = [
            (VK::UP, -1),
            (VK::DOWN, 1),
            (VK::PRIOR, -(G::ROWS as isize)),
            (VK::NEXT, G::ROWS as isize),
        ]
        .into_iter()
        .find(|(k, _)| *k == key)
        {
            self.guides.shift(step);
        }
        None
    }
    fn guide_target_label(&self, key: &GuideKey) -> String {
        let short = |text: &str| {
            let mut chars = text.chars();
            let mut result = chars.by_ref().take(11).collect::<String>();
            if chars.next().is_some() {
                result.push('…');
            }
            result
        };
        format!(
            "第{}版　{}　{}",
            key.0.number(),
            short(crate::guides::Guides::name(&self.sheet, key)),
            short(key.1.as_str())
        )
    }
    pub(super) fn guide_confirm(&self, g: G) -> Option<String> {
        let key = self.guides.chosen()?;
        match g {
            G::Transfer => {
                let target = self.guide_key_for_selection()?;
                Some(format!(
                    "引継元　{}\n引継先　{}",
                    self.guide_target_label(key),
                    self.guide_target_label(&target)
                ))
            }
            G::Dismiss => Some(format!(
                "第{}版の {} を要確認から外しますか？　旧版の記録は残ります。",
                key.0.number(),
                key.1.as_str()
            )),
            G::Detach => Some("手順書の参照を解除しますか？　ファイルは削除しません。".into()),
            G::Back
            | G::Show
            | G::Open
            | G::Previous
            | G::Next
            | G::Refresh
            | G::Read
            | G::Locate
            | G::Row(_)
            | G::Owner
            | G::Attach => None,
        }
    }
    pub(super) fn guide_action(&mut self, g: G, value: Option<&str>, size: (i32, i32)) {
        match g {
            G::Show | G::Refresh => {
                let key = if g == G::Show {
                    self.guide_key_for_selection()
                } else {
                    self.guides.chosen().cloned()
                };
                if self.apply(Drawing::Guides(None)) {
                    self.guides.rebuild(&self.sheet, key.as_ref());
                }
            }
            G::Back => self.guides.open = false,
            G::Row(i) => self.guides.select(i),
            G::Previous => self.guides.shift(-(G::ROWS as isize)),
            G::Next => self.guides.shift(G::ROWS as isize),
            G::Open | G::Read => {}
            G::Locate => {
                self.selected = self.guides.chosen().map(|k| k.1.clone());
                self.guides.open = false;
                self.view.fit(&self.sheet.process, size);
            }
            G::Owner | G::Attach | G::Transfer | G::Dismiss | G::Detach => {
                self.change_guide(g, value)
            }
        }
    }
    fn change_guide(&mut self, g: G, value: Option<&str>) {
        let Some(key) = self.guides.chosen().cloned() else {
            return;
        };
        let target = self.guide_key_for_selection();
        let action = match g {
            G::Owner => Change::Owner(&key.1, value.unwrap_or("")),
            G::Attach => {
                let Some(path) = value else { return };
                Change::Document(&key.1, path)
            }
            G::Detach => Change::Document(&key.1, ""),
            G::Transfer => {
                let Some(id) = &target else { return };
                Change::Transfer(&key, &id.1)
            }
            G::Dismiss => Change::Dismiss(&key),
            G::Back
            | G::Show
            | G::Open
            | G::Previous
            | G::Next
            | G::Refresh
            | G::Read
            | G::Locate
            | G::Row(_) => return,
        };
        if self.apply(Drawing::Guides(Some(action))) {
            let select = if g == G::Transfer {
                target.as_ref()
            } else {
                Some(&key)
            };
            self.guides.rebuild(&self.sheet, select);
        }
    }
    pub(crate) fn manual(&mut self, tool: G) -> Option<String> {
        let key = if tool == G::Open {
            self.guide_key_for_selection()?
        } else {
            self.guides.chosen()?.clone()
        };
        if !self.apply(Drawing::Guides(None)) {
            return None;
        }
        if self.sheet.missing.contains(&key) {
            self.notice = "参照切れです。「担当・資料」で手順書を指定し直してください";
            return None;
        }
        let guide = self.sheet.business()?.guide(&key)?;
        (!guide.path().is_empty()).then(|| guide.path().into())
    }
}
