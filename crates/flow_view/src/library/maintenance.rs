use super::{B, Library, RevisionId, Sheet, String, format};
use alloc::string::ToString;
use flow_domain::{CheckRecord, Day, Maintenance};

pub(crate) fn owner(name: &str) -> &str {
    if name.is_empty() { "未割当" } else { name }
}
pub(crate) fn date(day: Option<Day>) -> String {
    day.map(|d| d.to_string())
        .unwrap_or_else(|| "未設定".into())
}
pub(crate) fn status(plan: &Maintenance, day: Day) -> (&'static str, &'static str) {
    let check = if plan.needs_check(day) {
        "要確認"
    } else {
        "確認済み"
    };
    let due = match plan.due() {
        Some(d) if d < day => "期限超過",
        Some(d) if d == day => "本日期限",
        Some(_) => "期限前",
        None => "—",
    };
    (check, due)
}
impl Library {
    pub(crate) fn check_count(&self, s: &Sheet, day: Day) -> usize {
        self.rows
            .iter()
            .filter(|&&i| s.entries[i].maintenance().needs_check(day))
            .count()
    }
    pub(crate) fn in_records(&self) -> bool {
        !self.records.is_empty()
    }
    pub(crate) fn toggle_records(&mut self, s: &Sheet) {
        let Some(item) = self.chosen(s) else { return };
        if self.in_records() {
            self.refresh(s, Some(item.id()), &self.query.clone());
        } else {
            self.records = item
                .revisions()
                .rev()
                .flat_map(|v| {
                    (0..v.maintenance().records().len())
                        .rev()
                        .map(move |i| (v.id(), i))
                })
                .collect();
            self.selected = 0;
        }
    }
    pub(crate) fn record<'a>(
        &self,
        s: &'a Sheet,
        i: usize,
    ) -> Option<(RevisionId, &'a CheckRecord)> {
        let &(rev, n) = self.records.get(self.page() * self.page_size() + i)?;
        Some((
            rev,
            self.row(s, i)?
                .version(rev)?
                .maintenance()
                .records()
                .get(n)?,
        ))
    }
    pub(super) fn maintenance_label(&self, s: &Sheet, tool: B) -> String {
        if tool == B::Maintenance && self.in_records() {
            return "見直しに戻る".into();
        }
        if tool == B::Maintenance {
            return "業務一覧へ".into();
        }

        if tool == B::Search {
            return "担当で検索".into();
        }
        let B::Row(i) = tool else {
            return tool.label().into();
        };
        let selected = if self.index() == i {
            "　選択中"
        } else {
            ""
        };
        if let Some((rev, r)) = self.record(s, i) {
            return format!(
                "第{}版　{}　{}　{}　次回 {}{}",
                rev.number(),
                r.day(),
                owner(r.owner()),
                r.result(),
                date(r.next()),
                selected
            );
        }
        let (Some(item), Some(day)) = (self.row(s, i), s.today) else {
            return String::new();
        };
        let plan = item.maintenance();
        let (check, due) = status(plan, day);
        format!(
            "業務 {:04}　{}　第{}版　{}　{}　{}　{}{}",
            item.id().number(),
            item.name(),
            item.revision().number(),
            owner(plan.owner()),
            date(plan.due()),
            due,
            check,
            selected
        )
    }
}

#[test]
fn maintenance_filters_by_owner_and_pages_records() -> Result<(), &'static str> {
    use flow_domain::{
        Business, BusinessId, ElementId, FlowNode, MaintenanceChange as Change, NodeKind, Process,
    };
    let day = Day::parse("2026-12-20").ok_or("day")?;
    let id = ElementId::parse("task").map_err(|_| "task")?;
    let process = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![FlowNode::new(
        id,
        NodeKind::Task,
        None
    )]);
    let first = Business::first(BusinessId::new(1).ok_or("id")?, "購買", process.clone())
        .ok_or("business")?;
    let mut b = Business::first(BusinessId::new(2).ok_or("id")?, "申請", process.clone())
        .ok_or("business")?;
    let rev = b.revision();
    b = b.maintain(rev, day, Change::Owner("購買")).ok_or("owner")?;
    for n in 0..=B::HISTORY_ROWS {
        b = b
            .maintain(rev, day, Change::Confirm(&format!("記録{n}"), None))
            .ok_or("record")?;
    }
    let sheet = Sheet::new(process, false, false).on_day(day).with_ledger(
        "台帳".into(),
        alloc::sync::Arc::new(alloc::vec![first, b]),
        None,
    );
    let mut list = Library::new();
    list.maintenance = true;
    list.refresh(&sheet, None, "未割当");
    assert_eq!(list.count(), 1);
    assert_eq!(list.check_count, 1);
    assert!(!list.available(&sheet, B::Records));
    list.refresh(&sheet, None, "購買");
    assert_eq!(list.count(), 1);
    assert!(list.label(&sheet, B::Row(0)).contains("確認済み"));
    list.toggle_records(&sheet);
    list.shift(B::HISTORY_ROWS as isize);
    assert_eq!(
        list.record(&sheet, 0).map(|(_, r)| r.result()),
        Some("記録0")
    );
    list.toggle_records(&sheet);
    assert_eq!(list.query, "購買");
    assert_eq!(list.chosen(&sheet).map(Business::revision), Some(rev));
    Ok(())
}
