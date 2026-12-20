use crate::{CheckRecord, Day, MaintenanceChange as Change};
use alloc::{string::String, vec::Vec};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Maintenance {
    owner: String,
    due: Option<Day>,
    records: Vec<CheckRecord>,
}
pub(super) fn owner(s: &str) -> Option<String> {
    if s.trim().is_empty() {
        Some(String::new())
    } else {
        crate::business::short_text(s)
    }
}
impl Maintenance {
    pub(crate) fn empty() -> Self {
        Self {
            owner: String::new(),
            due: None,
            records: Vec::new(),
        }
    }
    pub(crate) fn inherited(&self) -> Self {
        Self {
            owner: self.owner.clone(),
            due: self.due,
            records: Vec::new(),
        }
    }
    pub fn owner(&self) -> &str {
        &self.owner
    }
    pub fn due(&self) -> Option<Day> {
        self.due
    }
    pub fn records(&self) -> &[CheckRecord] {
        &self.records
    }
    pub fn needs_check(&self, today: Day) -> bool {
        self.records.is_empty() || self.due.is_some_and(|d| d <= today)
    }
    pub(crate) fn change(&mut self, today: Day, change: Change<'_>) -> Option<()> {
        match change {
            Change::Owner(name) => self.owner = owner(name)?,
            Change::Due(day) => self.due = day,
            Change::Confirm(result, next) => {
                self.records
                    .push(CheckRecord::new(today, &self.owner, result, next)?);
                self.due = next;
            }
        }
        Some(())
    }
    pub fn from_saved(name: &str, due: Option<Day>, records: Vec<CheckRecord>) -> Option<Self> {
        Some(Self {
            owner: owner(name)?,
            due,
            records,
        })
    }
}

#[test]
fn maintenance_deadline_and_unset_are_evaluated_on_fixed_days() -> Result<(), &'static str> {
    let today = Day::parse("2028-02-29").ok_or("date")?;
    let next = Day::parse("2028-03-01").ok_or("date")?;
    let mut m = Maintenance::empty();
    assert!(m.needs_check(today));
    assert!(m.change(today, Change::Confirm(" ", None)).is_none());
    assert!(
        m.change(today, Change::Confirm("済", Some(today)))
            .is_none()
    );
    m.change(today, Change::Confirm("済", Some(next)))
        .ok_or("record")?;
    assert!(!m.needs_check(today));
    assert!(m.needs_check(next));
    assert!(m.needs_check(Day::parse("2028-03-02").ok_or("day")?));
    m.change(next, Change::Confirm("再確認", None))
        .ok_or("record")?;
    assert!(!m.needs_check(next));
    assert_eq!(m.records().len(), 2);
    assert!(m.inherited().needs_check(next));
    Ok(())
}
