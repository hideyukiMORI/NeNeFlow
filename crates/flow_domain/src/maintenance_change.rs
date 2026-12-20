use crate::Day;
pub enum MaintenanceChange<'a> {
    Owner(&'a str),
    Due(Option<Day>),
    Confirm(&'a str, Option<Day>),
}
