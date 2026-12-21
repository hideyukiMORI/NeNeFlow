use crate::FileStatus;
use alloc::{string::String, sync::Arc, vec::Vec};
use flow_domain::{Business, Edition, Process};

pub struct Sheet {
    pub(crate) today: Option<flow_domain::Day>,
    pub(crate) missing: alloc::collections::BTreeSet<crate::GuideKey>,
    pub(crate) book: Option<String>,
    pub(crate) entries: Arc<Vec<Business>>,
    pub(crate) edition: Option<Edition>,
    pub(crate) external_notice: Option<crate::ExternalNotice>,
    pub(crate) file: Option<alloc::string::String>,
    pub(crate) status: crate::FileStatus,
    pub(crate) dirty: bool,
    pub(crate) process: Process,
    pub(crate) undo: bool,
    pub(crate) redo: bool,
}

impl Sheet {
    pub fn on_day(mut self, day: flow_domain::Day) -> Self {
        self.today = Some(day);
        self
    }
    pub fn with_missing_guides(
        mut self,
        missing: alloc::collections::BTreeSet<crate::GuideKey>,
    ) -> Self {
        self.missing = missing;
        self
    }
    pub(crate) fn version(&self) -> Option<&flow_domain::Revision> {
        let (Edition::Current(id) | Edition::Historical(id)) = self.edition? else {
            return None;
        };
        self.business()?.version(id)
    }
    pub fn with_ledger(
        mut self,
        title: String,
        entries: Arc<Vec<Business>>,
        edition: Option<Edition>,
    ) -> Self {
        self.book = Some(title);
        self.entries = entries;
        self.edition = edition;
        self
    }
    pub(crate) fn business(&self) -> Option<&Business> {
        let id = self.edition?.business();
        self.entries.iter().find(|b| b.id() == id)
    }
    pub(crate) fn shown_revision(&self, item: &Business) -> u32 {
        if let Some(Edition::Historical(id)) = self.edition {
            id.number()
        } else {
            item.revision().number()
        }
    }
    pub(crate) fn published(&self) -> bool {
        matches!(
            self.edition,
            Some(Edition::Current(_) | Edition::Historical(_))
        )
    }
    pub fn with_external_notice(mut self, notice: Option<crate::ExternalNotice>) -> Self {
        self.external_notice = notice;
        self
    }
    pub(crate) fn read_only(&self) -> bool {
        self.process.is_review_only() || self.published()
    }
    pub(crate) fn title(&self) -> &str {
        self.title_for(crate::language::Language::Ja.text())
    }
    pub(crate) fn title_for(&self, t: &'static crate::canvas_text::CanvasText) -> &str {
        self.business()
            .map(Business::name)
            .or(self.file.as_deref())
            .unwrap_or(t.blank)
    }
    pub(crate) fn status_label(&self) -> &'static str {
        self.status_for(crate::language::Language::Ja.text())
    }
    pub(crate) fn status_for(&self, t: &'static crate::canvas_text::CanvasText) -> &'static str {
        match self.status {
            FileStatus::Saving => t.saving,
            FileStatus::Opening => t.opening,
            FileStatus::Idle if self.edition.is_some() => self.edition_label(),
            FileStatus::Idle if self.read_only() => t.read_only,
            crate::FileStatus::Idle if self.dirty => t.dirty,
            FileStatus::Idle if self.external_notice.is_some() => t.external,
            crate::FileStatus::Idle if self.file.is_some() => t.saved,
            crate::FileStatus::Idle => t.fresh,
        }
    }
    fn edition_label(&self) -> &'static str {
        match self.edition {
            Some(Edition::Historical(_)) => "旧版",
            Some(Edition::Current(_)) => "現行版",
            Some(Edition::Draft(_)) if self.dirty => "下書き＊",
            Some(Edition::Draft(_)) => "下書き",
            None => "",
        }
    }
    pub fn with_file(
        mut self,
        name: Option<alloc::string::String>,
        dirty: bool,
        status: crate::FileStatus,
    ) -> Self {
        self.file = name;
        self.dirty = dirty;
        self.status = status;
        self
    }
    pub fn new(process: Process, undo: bool, redo: bool) -> Self {
        Self {
            today: None,
            missing: alloc::collections::BTreeSet::new(),
            book: None,
            entries: Arc::new(Vec::new()),
            edition: None,
            external_notice: None,
            file: None,
            status: crate::FileStatus::Idle,
            dirty: false,
            process,
            undo,
            redo,
        }
    }
}
