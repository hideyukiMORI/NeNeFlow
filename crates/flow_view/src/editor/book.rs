use super::{Drawing, Editor, String, Tool, format};
use crate::{BookCommand as Command, Edition, action::Action, book_tool::BookTool as B};
use winsafe::co::VK;

impl Editor {
    pub(super) fn show_book(&mut self) {
        self.cancel();
        self.library.open = true;
        self.library.maintenance = false;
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
            (VK::PRIOR, -(self.library.page_size() as isize)),
            (VK::NEXT, self.library.page_size() as isize),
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
            B::Maintenance | B::Records | B::Backup | B::Recover => None,
            B::Owner => Some((
                "見直し担当（空欄で未割当）",
                self.library
                    .chosen(&self.sheet)?
                    .maintenance()
                    .owner()
                    .into(),
            )),
            B::Due => Some((
                "見直し期限　YYYY-MM-DD（空欄で解除）",
                self.library
                    .chosen(&self.sheet)?
                    .maintenance()
                    .due()
                    .map(|d| format!("{d}"))
                    .unwrap_or_default(),
            )),
            B::Record => Some(("確認結果　1 / 2（1〜120文字）", String::new())),
            B::Search if self.library.maintenance => Some((
                "担当で検索（未割当も検索可能・空欄で全件）",
                self.library.query.clone(),
            )),
            B::Publish => Some(("改訂を確定　改訂理由（1〜120文字）", String::new())),
            B::Compare | B::History | B::Restore => None,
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
    pub(crate) fn surface_name(&self) -> &'static str {
        if self.guides.open {
            return "NeNe Flow　担当・資料";
        }
        if !self.library.open {
            "NeNe Flow　業務フローの作図"
        } else if self.library.in_records() {
            "NeNe Flow　確認履歴"
        } else if self.library.maintenance {
            "NeNe Flow　見直し一覧"
        } else if self.library.in_history() {
            "NeNe Flow　版履歴"
        } else {
            "NeNe Flow　業務一覧"
        }
    }
    pub(crate) fn book_description(&self) -> String {
        if self.library.in_history()
            && let Some(item) = self.library.chosen(&self.sheet)
        {
            return format!(
                "版履歴　業務 {:04}　{}　現行 第{}版　{}　{}",
                item.id().number(),
                item.name(),
                item.revision().number(),
                self.library
                    .label(&self.sheet, B::Row(self.library.index())),
                self.book_hint()
            );
        }
        format!(
            "{}　{}　{}件　{}　{}",
            self.surface_name(),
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
        if self.library.in_records() {
            return "確認した時点の担当と次回予定を表示しています";
        }
        if self.library.maintenance {
            return "現行版の確認結果を記録します。改訂すると新しい版が要確認になります";
        }
        if self.sheet.dirty {
            return "別の図を開く前に、作図に戻って変更を保存してください";
        }
        if self.library.in_history() {
            return self.history_hint();
        }
        if self
            .library
            .chosen(&self.sheet)
            .is_some_and(|b| b.draft().is_some())
        {
            return "「改訂を確定」で保存した下書きが新しい現行版になります。比較は任意です";
        }
        if self.sheet.edition.is_some() {
            return "台帳の切替は作図に戻り、新規作成または BPMN を開いてから行えます";
        }
        "初版登録で現在の図を第1版に確定します。下書きの保存では現行版は変わりません"
    }
    fn history_hint(&self) -> &'static str {
        if self
            .library
            .chosen(&self.sheet)
            .is_some_and(|b| b.draft().is_some())
        {
            "保存した下書きがあります。復元するには先に改訂を確定してください"
        } else {
            "旧版は新しい下書きに復元できます。現行版と版履歴は変わりません"
        }
    }
    pub(super) fn book_action(&mut self, b: B, size: (i32, i32), value: Option<&str>) {
        match b {
            B::Maintenance if self.library.in_records() => self.library.toggle_records(&self.sheet),
            B::Maintenance => self.toggle_maintenance(),
            B::Records => self.library.toggle_records(&self.sheet),
            B::Owner | B::Due | B::Record => self.maintain(b, value.unwrap_or(""), None),
            B::Backup | B::Recover => {}
            B::Back => self.library.open = false,
            B::Row(i) => self.library.select(i),
            B::Previous => self.library.shift(-(self.library.page_size() as isize)),
            B::Next => self.library.shift(self.library.page_size() as isize),
            B::Search => self.library.refresh(&self.sheet, None, value.unwrap_or("")),
            B::Open | B::Create | B::Register | B::Rename => self.change_book(b, value),
            B::History => self.library.toggle(&self.sheet),
            B::Compare => self.active = false,
            B::Current | B::Draft | B::Publish | B::Restore => self.open_version(b, size, value),
        }
    }
    pub(crate) fn archive(&mut self, command: Command<'_>) {
        let restoring = matches!(command, Command::Recover(..));
        if self.apply(Drawing::Book(command)) {
            if restoring {
                self.library.refresh(&self.sheet, None, "");
                self.notice = "復元した新しい台帳を開きました。元の台帳は変更していません";
            } else {
                self.notice = "保存済みの台帳をバックアップしました。外部の手順書本体は含みません";
            }
        }
    }
    fn open_version(&mut self, b: B, size: (i32, i32), value: Option<&str>) {
        let Some(item) = self.library.chosen(&self.sheet) else {
            return;
        };
        let version = self.library.selected_version(&self.sheet).map(|v| v.id());
        let command = match b {
            B::Publish => Command::Publish(item.revision(), value.unwrap_or("")),
            B::Restore => {
                let Some(id) = version else { return };
                Command::Restore(id)
            }
            B::Current => {
                let edition = match version {
                    Some(id) if id != item.revision() => Edition::Historical(id),
                    Some(_) | None => Edition::Current(item.revision()),
                };
                Command::Select(edition)
            }
            B::Draft => Command::Select(Edition::Draft(item.id())),
            B::Back
            | B::Maintenance
            | B::Backup
            | B::Recover
            | B::Records
            | B::Owner
            | B::Record
            | B::Due
            | B::Row(_)
            | B::Search
            | B::Previous
            | B::Next
            | B::Open
            | B::Create
            | B::Rename
            | B::Register
            | B::Compare
            | B::History => return,
        };
        if self.apply(Drawing::Book(command)) {
            self.library.open = false;
            self.selected = None;
            self.view.fit(&self.sheet.process, size);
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
            B::Compare
            | B::Maintenance
            | B::Backup
            | B::Recover
            | B::Records
            | B::Owner
            | B::Record
            | B::Due
            | B::History
            | B::Restore
            | B::Publish
            | B::Back
            | B::Row(_)
            | B::Search
            | B::Current
            | B::Draft
            | B::Previous
            | B::Next => {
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
