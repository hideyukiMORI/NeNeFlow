use super::{Drawing, Editor, String, Tool, format};
use crate::{BookCommand as Command, Edition, action::Action, book_tool::BookTool as B};
use winsafe::co::VK;

impl Editor {
    pub(super) fn show_book(&mut self) {
        self.cancel();
        self.library.open = true;
        self.library
            .refresh(&self.sheet, self.sheet.edition.map(Edition::business), "");
    }
    pub(crate) fn book_focus(&self) -> Action {
        let tool = if self.library.count() > 0 {
            B::Row(self.library.index())
        } else {
            B::Back
        };
        Action::Draw(Tool::Book(tool))
    }
    pub(crate) fn book_key(&mut self, key: VK, focus: Action) -> Option<Action> {
        if key == VK::ESCAPE {
            return Some(Action::Draw(Tool::Book(B::Back)));
        }
        if key == VK::F2 {
            return Some(Action::Draw(Tool::Book(B::Rename)));
        }
        if key == VK::CHAR_F && winsafe::GetKeyState(VK::CONTROL).0 {
            return Some(Action::Draw(Tool::Book(B::Search)));
        }
        if key == VK::RETURN || key == VK::SPACE {
            return Some(focus);
        }
        if let Some((_, delta)) = [
            (VK::UP, -1),
            (VK::DOWN, 1),
            (VK::PRIOR, -(B::ROWS as isize)),
            (VK::NEXT, B::ROWS as isize),
        ]
        .into_iter()
        .find(|(k, _)| key == *k)
        {
            self.library.shift(delta);
        }
        None
    }
    pub(super) fn book_prompt(&self, b: B) -> Option<(&'static str, String)> {
        match b {
            B::Register => Some((
                "初版を確定して登録する業務名",
                self.sheet.title().trim_end_matches(".bpmn").into(),
            )),
            B::Rename => Some((
                "業務名を変更",
                self.library.chosen(&self.sheet)?.name().into(),
            )),
            B::Search => Some(("業務名で検索（空欄で全件）", self.library.query.clone())),
            B::Back
            | B::Open
            | B::Create
            | B::Row(_)
            | B::Previous
            | B::Next
            | B::Current
            | B::Draft => None,
        }
    }
    pub(crate) fn book_description(&self) -> String {
        format!(
            "業務一覧　{}　{}件　{}　{}",
            self.sheet.book.as_deref().unwrap_or("台帳なし"),
            self.library.count(),
            self.library
                .label(&self.sheet, B::Row(self.library.index())),
            self.book_hint()
        )
    }
    pub(crate) fn book_hint(&self) -> &'static str {
        if !self.notice.is_empty() {
            return self.notice;
        }
        if self.sheet.book.is_none() {
            return "新しい台帳を作成するか、保存した .flowbook を開いてください";
        }
        if self.sheet.dirty {
            return "別の図を開く前に、作図に戻って変更を保存してください";
        }
        if self.sheet.edition.is_some() {
            return "台帳の切替は作図に戻り、新規作成または BPMN を開いてから行えます";
        }
        "初版登録で現在の図を第1版に確定します。下書きの保存では現行版は変わりません"
    }
    pub(super) fn book_action(&mut self, b: B, size: (i32, i32), value: Option<&str>) {
        match b {
            B::Back => self.library.open = false,
            B::Row(i) => self.library.select(i),
            B::Previous => self.library.shift(-(B::ROWS as isize)),
            B::Next => self.library.shift(B::ROWS as isize),
            B::Search => self.library.refresh(&self.sheet, None, value.unwrap_or("")),
            B::Open | B::Create | B::Register | B::Rename => self.change_book(b, value),
            B::Current | B::Draft => {
                let Some(item) = self.library.chosen(&self.sheet) else {
                    return;
                };
                let edition = if b == B::Current {
                    Edition::Current(item.revision())
                } else {
                    Edition::Draft(item.id())
                };
                if self.apply(Drawing::Book(Command::Select(edition))) {
                    self.library.open = false;
                    self.selected = None;
                    self.view.fit(&self.sheet.process, size);
                }
            }
        }
    }
    fn change_book(&mut self, b: B, value: Option<&str>) {
        let Some(value) = value else { return };
        let command = match b {
            B::Create => Command::Create(value),
            B::Open => Command::Open(value),
            B::Register => Command::Register(value),
            B::Rename => {
                let Some(item) = self.library.chosen(&self.sheet) else {
                    return;
                };
                Command::Rename(item.id(), value)
            }
            B::Back | B::Row(_) | B::Search | B::Current | B::Draft | B::Previous | B::Next => {
                return;
            }
        };
        let key = self.library.chosen(&self.sheet).map(|b| b.id());
        if self.apply(Drawing::Book(command)) {
            let active = if b == B::Rename {
                key
            } else {
                self.sheet.edition.map(Edition::business)
            };
            self.library.refresh(&self.sheet, active, "");
            if b == B::Register {
                self.library.open = false;
            }
        }
    }
}
