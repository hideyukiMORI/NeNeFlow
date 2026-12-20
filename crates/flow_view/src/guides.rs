use crate::{Edition, GuideKey, Sheet, guide_tool::GuideTool as G};
use alloc::{format, string::String, vec::Vec};
use flow_domain::{ElementId, FlowNode, Guide};
pub(crate) struct Guides {
    pub(crate) open: bool,
    pub(crate) rows: Vec<GuideKey>,
    selected: usize,
}
impl Guides {
    pub(crate) fn new() -> Self {
        Self {
            open: false,
            rows: Vec::new(),
            selected: 0,
        }
    }
    pub(crate) fn rebuild(&mut self, s: &Sheet, key: Option<&GuideKey>) {
        let Some(v) = s.version() else { return };
        self.rows.clear();
        if matches!(s.edition, Some(Edition::Current(_)))
            && let Some(b) = s.business()
        {
            self.rows.extend(b.pending().iter().cloned());
        }
        self.rows
            .extend(v.process().nodes().iter().map(|n| (v.id(), n.id().clone())));
        self.rows
            .sort_by_key(|k| (!s.missing.contains(k), k.0 == v.id()));
        self.selected = key
            .and_then(|key| self.rows.iter().position(|k| k == key))
            .unwrap_or(0);
        self.open = true;
    }
    pub(crate) fn page(&self) -> usize {
        self.selected / G::ROWS
    }
    pub(crate) fn index(&self) -> usize {
        self.selected % G::ROWS
    }
    pub(crate) fn shift(&mut self, step: isize) {
        self.selected = self
            .selected
            .saturating_add_signed(step)
            .min(self.rows.len().saturating_sub(1));
    }
    pub(crate) fn select(&mut self, i: usize) {
        if self.row(i).is_some() {
            self.selected = self.page() * G::ROWS + i;
        }
    }
    pub(crate) fn row(&self, i: usize) -> Option<&GuideKey> {
        self.rows.get(self.page() * G::ROWS + i)
    }
    pub(crate) fn chosen(&self) -> Option<&GuideKey> {
        self.rows.get(self.selected)
    }
    pub(crate) fn source<'a>(s: &'a Sheet, key: &GuideKey) -> Option<&'a FlowNode> {
        s.business()?
            .version(key.0)?
            .process()
            .nodes()
            .iter()
            .find(|n| n.id() == &key.1)
    }
    pub(crate) fn name<'a>(s: &'a Sheet, key: &GuideKey) -> &'a str {
        Self::source(s, key).map_or("不明な工程", |n| {
            n.name().unwrap_or_else(|| {
                crate::tool::kind_label(n.kind(), crate::language::Language::Ja.text())
            })
        })
    }
    pub(crate) fn pending(s: &Sheet, key: &GuideKey) -> bool {
        s.version().is_some_and(|v| v.id() != key.0)
    }
    pub(crate) fn status(s: &Sheet, key: &GuideKey) -> &'static str {
        match (Self::pending(s, key), s.missing.contains(key)) {
            (true, true) => "要確認・参照切れ",
            (true, false) => "改訂後要確認",
            (false, true) => "参照切れ",
            (false, false) if s.business().and_then(|b| b.guide(key)).is_some() => "登録済み",
            (false, false) => "未登録",
        }
    }
    pub(crate) fn label(&self, s: &Sheet, i: usize) -> String {
        let Some(k) = self.row(i) else {
            return String::new();
        };
        let guide = s.business().and_then(|b| b.guide(k));
        format!(
            "第{}版　{}　{}　{}　{}　{}{}",
            k.0.number(),
            k.1.as_str(),
            Self::name(s, k),
            guide.map_or("", Guide::owner),
            guide.map_or("", Guide::path),
            Self::status(s, k),
            if self.index() == i {
                "　選択中"
            } else {
                ""
            }
        )
    }
    pub(crate) fn available(&self, s: &Sheet, tool: G, target: Option<&ElementId>) -> bool {
        if !self.open || !s.published() {
            return false;
        }
        match tool {
            G::Back | G::Refresh => true,
            G::Previous => self.page() > 0,
            G::Next => (self.page() + 1) * G::ROWS < self.rows.len(),
            G::Row(i) => self.row(i).is_some(),
            G::Show | G::Open => false,
            G::Owner | G::Attach | G::Detach | G::Read | G::Locate | G::Transfer | G::Dismiss => {
                self.can_use(s, tool, target)
            }
        }
    }
    fn can_use(&self, s: &Sheet, tool: G, target: Option<&ElementId>) -> bool {
        let Some(key) = self.chosen() else {
            return false;
        };
        let pending = Self::pending(s, key);
        let editable = matches!(s.edition, Some(Edition::Current(_)));
        let doc = s
            .business()
            .and_then(|b| b.guide(key))
            .is_some_and(|g| !g.path().is_empty());
        match tool {
            G::Transfer => {
                pending
                    && editable
                    && target
                        .is_some_and(|id| s.version().is_some_and(|v| !v.guides().contains_key(id)))
            }
            G::Dismiss => pending && editable,
            G::Read => !pending && doc && !s.missing.contains(key),
            G::Locate => !pending,
            G::Owner | G::Attach => !pending && editable,
            G::Detach => !pending && editable && doc,
            G::Back | G::Refresh | G::Previous | G::Next | G::Row(_) | G::Show | G::Open => false,
        }
    }
}
