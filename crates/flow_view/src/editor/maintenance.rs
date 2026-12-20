use super::{Drawing, Editor};
use crate::book_tool::BookTool as B;
use flow_domain::{Business, Day, MaintenanceChange as Change};

impl Editor {
    pub(super) fn toggle_maintenance(&mut self) {
        let key = self.library.chosen(&self.sheet).map(Business::id);
        if !self.library.maintenance && !self.apply(Drawing::Maintenance(None)) {
            return;
        }
        self.library.maintenance = !self.library.maintenance;
        self.library.refresh(&self.sheet, key, "");
    }
    pub(crate) fn maintain(&mut self, tool: B, input: &str, result: Option<&str>) {
        let Some(item) = self.library.chosen(&self.sheet) else {
            return;
        };
        let rev = item.revision();
        let value = input.trim();
        let change = if tool == B::Owner {
            Change::Owner(value)
        } else {
            let date = if value.is_empty() {
                None
            } else if let Some(day) = Day::parse(value) {
                Some(day)
            } else {
                self.notice = "日付を YYYY-MM-DD 形式で入力してください";
                return;
            };
            if let Some(text) = result {
                Change::Confirm(text, date)
            } else if tool == B::Due {
                Change::Due(date)
            } else {
                return;
            }
        };
        if self.apply(Drawing::Maintenance(Some((rev, change)))) {
            self.library.refresh(
                &self.sheet,
                Some(rev.business()),
                &self.library.query.clone(),
            );
        }
    }
}
