use flow_domain::Process;

pub struct Sheet {
    pub(crate) external_notice: Option<&'static str>,
    pub(crate) file: Option<alloc::string::String>,
    pub(crate) status: crate::FileStatus,
    pub(crate) dirty: bool,
    pub(crate) process: Process,
    pub(crate) undo: bool,
    pub(crate) redo: bool,
}

impl Sheet {
    pub fn with_external_notice(mut self, notice: Option<&'static str>) -> Self {
        self.external_notice = notice;
        self
    }
    pub(crate) fn read_only(&self) -> bool {
        self.process.is_review_only()
    }
    pub(crate) fn title(&self) -> &str {
        self.file.as_deref().unwrap_or("新しい業務フロー")
    }
    pub(crate) fn status_label(&self) -> &'static str {
        match self.status {
            crate::FileStatus::Saving => "保存中",
            crate::FileStatus::Opening => "読込中",
            crate::FileStatus::Idle if self.read_only() => "読取専用",
            crate::FileStatus::Idle if self.dirty => "未保存",
            crate::FileStatus::Idle if self.external_notice.is_some() => "外部図",
            crate::FileStatus::Idle if self.file.is_some() => "保存済み",
            crate::FileStatus::Idle => "新規",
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
