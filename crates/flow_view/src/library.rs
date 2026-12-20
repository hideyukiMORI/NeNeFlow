use crate::{Sheet, book_tool::BookTool as B};
use alloc::{format, string::String, vec::Vec};
use flow_domain::{Business, BusinessId, Revision, RevisionId};

pub(crate) mod maintenance;
pub(crate) struct Library {
    pub(crate) maintenance: bool,
    pub(crate) check_count: usize,
    records: Vec<(RevisionId, usize)>,
    pub(crate) open: bool,
    pub(crate) query: String,
    history: Vec<RevisionId>,
    rows: Vec<usize>,
    selected: usize,
}
impl Library {
    pub(crate) fn new() -> Self {
        Self {
            maintenance: false,
            check_count: 0,
            records: Vec::new(),
            open: false,
            query: String::new(),
            history: Vec::new(),
            rows: Vec::new(),
            selected: 0,
        }
    }
    pub(crate) fn refresh(&mut self, s: &Sheet, key: Option<BusinessId>, query: &str) {
        self.history.clear();
        self.records.clear();
        self.query = query.trim().into();
        let search = self.query.to_lowercase();
        self.rows = s
            .entries
            .iter()
            .enumerate()
            .filter(|(_, b)| {
                (if self.maintenance {
                    maintenance::owner(b.maintenance().owner())
                } else {
                    b.name()
                })
                .to_lowercase()
                .contains(&search)
            })
            .map(|(i, _)| i)
            .collect();
        self.check_count = s.today.map_or(0, |day| self.check_count(s, day));
        self.selected = self
            .rows
            .iter()
            .position(|i| Some(s.entries[*i].id()) == key)
            .unwrap_or(0);
    }
    pub(crate) fn count(&self) -> usize {
        if self.in_records() {
            self.records.len()
        } else if self.in_history() {
            self.history.len()
        } else {
            self.rows.len()
        }
    }
    pub(crate) fn page_size(&self) -> usize {
        if self.in_history() || self.in_records() {
            B::HISTORY_ROWS
        } else {
            B::ROWS
        }
    }
    pub(crate) fn page(&self) -> usize {
        self.selected / self.page_size()
    }
    pub(crate) fn index(&self) -> usize {
        self.selected % self.page_size()
    }
    pub(crate) fn shift(&mut self, step: isize) {
        self.selected = self
            .selected
            .saturating_add_signed(step)
            .min(self.count().saturating_sub(1));
    }
    pub(crate) fn select(&mut self, i: usize) {
        let n = self.page() * self.page_size() + i;
        if n < self.count() {
            self.selected = n;
        }
    }
    pub(crate) fn row<'a>(&self, s: &'a Sheet, i: usize) -> Option<&'a Business> {
        if i >= self.page_size() {
            return None;
        }
        let offset = self.page() * self.page_size() + i;
        if self.in_history() || self.in_records() {
            let id = if self.in_records() {
                self.records.get(offset)?.0
            } else {
                *self.history.get(offset)?
            }
            .business();
            return s
                .entries
                .get(id.number() as usize - 1)
                .filter(|b| b.id() == id);
        }
        s.entries.get(*self.rows.get(offset)?)
    }
    pub(crate) fn chosen<'a>(&self, s: &'a Sheet) -> Option<&'a Business> {
        self.row(s, self.index())
    }
    pub(crate) fn actions(&self) -> &'static [crate::action::Action] {
        if self.in_records() {
            &B::RECORDS
        } else if self.maintenance {
            &B::PLANS
        } else if self.in_history() {
            &B::VERSIONS
        } else {
            &B::ACTIONS
        }
    }
    pub(crate) fn in_history(&self) -> bool {
        !self.history.is_empty()
    }
    pub(crate) fn version<'a>(&self, s: &'a Sheet, i: usize) -> Option<&'a Revision> {
        self.row(s, i)?
            .version(*self.history.get(self.page() * self.page_size() + i)?)
    }
    pub(crate) fn selected_version<'a>(&self, s: &'a Sheet) -> Option<&'a Revision> {
        self.version(s, self.index())
    }
    pub(crate) fn toggle(&mut self, s: &Sheet) {
        let Some(item) = self.chosen(s) else { return };
        if self.in_history() {
            self.refresh(s, Some(item.id()), &self.query.clone());
        } else {
            self.history = item.revisions().rev().map(Revision::id).collect();
            self.selected = 0;
        }
    }
    fn can_change(&self, s: &Sheet, tool: B) -> bool {
        let Some(item) = self.chosen(s) else {
            return false;
        };
        if s.dirty {
            return false;
        }
        if let Some(v) = self.selected_version(s) {
            return v.id() != item.revision()
                && (tool == B::Compare || (tool == B::Restore && item.draft().is_none()));
        }
        tool != B::Restore
            && item
                .draft()
                .is_some_and(|p| tool == B::Compare || !p.nodes().is_empty())
    }
    pub(crate) fn available(&self, s: &Sheet, tool: B) -> bool {
        if !self
            .actions()
            .contains(&crate::action::Action::Draw(crate::tool::Tool::Book(tool)))
        {
            return false;
        }
        match tool {
            B::Maintenance => s.book.is_some(),
            B::Records => self
                .chosen(s)
                .is_some_and(|b| b.revisions().any(|v| !v.maintenance().records().is_empty())),
            B::Owner | B::Due | B::Record | B::History => self.count() > 0,
            B::Compare | B::Publish | B::Restore => self.can_change(s, tool),
            B::Back => true,
            B::Backup => s.book.is_some() && s.status == crate::FileStatus::Idle,
            B::Recover => s.edition.is_none() && s.status == crate::FileStatus::Idle,
            B::Open | B::Create => s.edition.is_none(),
            B::Register => {
                s.book.is_some()
                    && s.edition.is_none()
                    && !s.read_only()
                    && !s.process.nodes().is_empty()
            }
            B::Search => s.book.is_some(),
            B::Rename => self.count() > 0,
            B::Current | B::Draft => self.count() > 0 && !s.dirty,
            B::Previous => self.page() > 0,
            B::Next => (self.page() + 1) * self.page_size() < self.count(),
            B::Row(i) => self.row(s, i).is_some(),
        }
    }
    pub(crate) fn label(&self, s: &Sheet, tool: B) -> String {
        if self.maintenance {
            return self.maintenance_label(s, tool);
        }
        if self.in_history() && tool == B::History {
            return "一覧に戻る".into();
        }
        if self.in_history() && tool == B::Current {
            return "選択版を開く".into();
        }
        if let B::Row(i) = tool
            && let Some(v) = self.version(s, i)
        {
            return format!(
                "第{}版　{}{}",
                v.id().number(),
                v.reason(),
                if self.index() == i {
                    "　選択中"
                } else {
                    ""
                }
            );
        }
        if let B::Row(i) = tool
            && let Some(item) = self.row(s, i)
        {
            return format!(
                "業務 {:04}　{}　第{}版　{}{}",
                item.id().number(),
                item.name(),
                item.revision().number(),
                draft_label(item),
                if self.index() == i {
                    "　選択中"
                } else {
                    ""
                }
            );
        }
        tool.label().into()
    }
}
pub(crate) fn draft_label(item: &Business) -> &'static str {
    if item.draft().is_some() {
        "下書きあり"
    } else {
        "未作成"
    }
}

#[test]
fn ledger_search_pages_and_returns_stable_ids() -> Result<(), &'static str> {
    use alloc::sync::Arc;
    use flow_domain::{ElementId, FlowNode, NodeKind, Process};
    let id = ElementId::parse("task").map_err(|_| "id")?;
    let node = FlowNode::new(id, NodeKind::Task, Some("申請".into()));
    let p = Process::new(None, None, Vec::new()).with_nodes(alloc::vec![node]);
    let mut entries = Vec::new();
    for n in 1..=12 {
        let id = BusinessId::new(n).ok_or("id")?;
        let name = if n == 11 { "本社 ABC" } else { "支店" };
        entries.push(Business::first(id, name, p.clone()).ok_or("name")?);
    }
    let sheet = Sheet::new(p, false, false).with_ledger("台帳".into(), Arc::new(entries), None);
    let mut list = Library::new();
    list.refresh(&sheet, None, "");
    list.shift(10);
    assert_eq!(list.page(), 1);
    assert_eq!(list.chosen(&sheet).map(Business::id), BusinessId::new(11));
    list.refresh(&sheet, None, "abc");
    assert_eq!(list.count(), 1);
    assert_eq!(list.chosen(&sheet).map(Business::id), BusinessId::new(11));
    list.refresh(&sheet, None, "なし");

    assert!(!list.available(&sheet, B::Current));
    assert!(!list.available(&sheet, B::Draft));
    verify_backup_actions(&list, sheet);
    Ok(())
}

#[test]
fn ledger_history_pages_keep_revision_identity_and_search() -> Result<(), &'static str> {
    use flow_domain::{ElementId, FlowNode, NodeKind, Process};
    let id = ElementId::parse("task").map_err(|_| "id")?;
    let node = FlowNode::new(id, NodeKind::Task, Some("申請".into()));
    let p = Process::new(None, None, Vec::new()).with_nodes(alloc::vec![node]);
    let mut b =
        Business::first(BusinessId::new(1).ok_or("id")?, "購買申請", p.clone()).ok_or("first")?;
    for _ in 0..B::HISTORY_ROWS {
        b = b
            .with_draft(p.clone())
            .and_then(|item| item.published("改訂"))
            .ok_or("publish")?;
    }
    let mut s = Sheet::new(p, false, false).with_ledger(
        "台帳".into(),
        alloc::sync::Arc::new(alloc::vec![b]),
        None,
    );
    verify_history_pages(&mut s);
    Ok(())
}

#[cfg(test)]
fn verify_history_pages(s: &mut Sheet) {
    let mut list = Library::new();
    list.refresh(s, None, "購買");
    list.toggle(s);
    assert!(!list.available(s, B::Restore));
    assert!(!list.available(s, B::Compare));
    list.shift(list.page_size() as isize);
    assert_eq!(list.page(), 1);
    assert_eq!(list.selected_version(s).map(|v| v.id().number()), Some(1));
    assert!(list.available(s, B::Restore));
    assert!(list.available(s, B::Compare));
    s.dirty = true;
    assert!(!list.available(s, B::Restore));
    list.toggle(s);
    assert_eq!(list.query, "購買");
    assert_eq!(list.count(), 1);
}

#[cfg(test)]
fn verify_backup_actions(list: &Library, mut sheet: Sheet) {
    assert!(list.available(&sheet, B::Backup));
    assert!(list.available(&sheet, B::Recover));
    sheet.edition = Some(crate::Edition::Current(sheet.entries[0].revision()));
    assert!(list.available(&sheet, B::Backup));
    assert!(!list.available(&sheet, B::Recover));
    sheet.edition = None;
    sheet.book = None;
    assert!(!list.available(&sheet, B::Backup));
    assert!(list.available(&sheet, B::Recover));
}
