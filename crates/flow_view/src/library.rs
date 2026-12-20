use crate::{Sheet, book_tool::BookTool as B};
use alloc::{format, string::String, vec::Vec};
use flow_domain::{Business, BusinessId};

pub(crate) struct Library {
    pub(crate) open: bool,
    pub(crate) query: String,
    rows: Vec<usize>,
    selected: usize,
}
impl Library {
    pub(crate) fn new() -> Self {
        Self {
            open: false,
            query: String::new(),
            rows: Vec::new(),
            selected: 0,
        }
    }
    pub(crate) fn refresh(&mut self, s: &Sheet, key: Option<BusinessId>, query: &str) {
        self.query = query.trim().into();
        let search = self.query.to_lowercase();
        self.rows = s
            .entries
            .iter()
            .enumerate()
            .filter(|(_, b)| b.name().to_lowercase().contains(&search))
            .map(|(i, _)| i)
            .collect();
        self.selected = self
            .rows
            .iter()
            .position(|i| Some(s.entries[*i].id()) == key)
            .unwrap_or(0);
    }
    pub(crate) fn count(&self) -> usize {
        self.rows.len()
    }
    pub(crate) fn page(&self) -> usize {
        self.selected / B::ROWS
    }
    pub(crate) fn index(&self) -> usize {
        self.selected % B::ROWS
    }
    pub(crate) fn shift(&mut self, step: isize) {
        self.selected = self
            .selected
            .saturating_add_signed(step)
            .min(self.count().saturating_sub(1));
    }
    pub(crate) fn select(&mut self, i: usize) {
        let n = self.page() * B::ROWS + i;
        if n < self.count() {
            self.selected = n;
        }
    }
    pub(crate) fn row<'a>(&self, s: &'a Sheet, i: usize) -> Option<&'a Business> {
        s.entries.get(*self.rows.get(self.page() * B::ROWS + i)?)
    }
    pub(crate) fn chosen<'a>(&self, s: &'a Sheet) -> Option<&'a Business> {
        self.row(s, self.index())
    }
    pub(crate) fn available(&self, s: &Sheet, tool: B) -> bool {
        match tool {
            B::Back => true,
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
            B::Next => (self.page() + 1) * B::ROWS < self.count(),
            B::Row(i) => self.row(s, i).is_some(),
        }
    }
    pub(crate) fn label(&self, s: &Sheet, tool: B) -> String {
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
    Ok(())
}
