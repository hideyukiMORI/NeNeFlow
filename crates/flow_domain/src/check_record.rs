use crate::{Day, business::short_text};
use alloc::string::String;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckRecord {
    day: Day,
    owner: String,
    result: String,
    next: Option<Day>,
}
impl CheckRecord {
    pub fn valid_result(value: &str) -> bool {
        short_text(value).is_some()
    }
    pub fn new(day: Day, owner: &str, result: &str, next: Option<Day>) -> Option<Self> {
        if next.is_some_and(|n| n <= day) {
            return None;
        }
        Some(Self {
            day,
            owner: super::maintenance::owner(owner)?,
            result: short_text(result)?,
            next,
        })
    }
    pub fn day(&self) -> Day {
        self.day
    }
    pub fn owner(&self) -> &str {
        &self.owner
    }
    pub fn result(&self) -> &str {
        &self.result
    }
    pub fn next(&self) -> Option<Day> {
        self.next
    }
}
