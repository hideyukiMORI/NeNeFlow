use super::{Failure, Vec, field, number, text};
use alloc::string::ToString;
use flow_domain::{CheckRecord, Day, Maintenance};

fn date(out: &mut Vec<u8>, day: Option<Day>) -> Result<(), Failure> {
    field(
        out,
        day.map(|d| d.to_string()).unwrap_or_default().as_bytes(),
    )
}
pub(super) fn encode(out: &mut Vec<u8>, plan: &Maintenance) -> Result<(), Failure> {
    field(out, plan.owner().as_bytes())?;
    date(out, plan.due())?;
    out.extend_from_slice(&(plan.records().len() as u32).to_le_bytes());
    for record in plan.records() {
        date(out, Some(record.day()))?;
        field(out, record.owner().as_bytes())?;
        field(out, record.result().as_bytes())?;
        date(out, record.next())?;
    }
    Ok(())
}
fn optional(data: &mut &[u8]) -> Result<Option<Day>, Failure> {
    let value = text(data)?;
    if value.is_empty() {
        return Ok(None);
    }
    Day::parse(value).map(Some).ok_or(Failure::Format)
}
pub(super) fn load(data: &mut &[u8]) -> Result<Maintenance, Failure> {
    let name = text(data)?;
    let due = optional(data)?;
    let mut records = Vec::new();
    for _ in 0..number(data)? {
        let day = optional(data)?.ok_or(Failure::Format)?;
        let owner = text(data)?;
        let result = text(data)?;
        let record = CheckRecord::new(day, owner, result, optional(data)?)
            .filter(|r| r.owner() == owner && r.result() == result)
            .ok_or(Failure::Format)?;
        records.push(record);
    }
    Maintenance::from_saved(name, due, records)
        .filter(|p| p.owner() == name)
        .ok_or(Failure::Format)
}

#[test]
fn maintenance_migrates_v3_and_keeps_results_on_the_checked_revision() -> Result<(), Failure> {
    use flow_domain::MaintenanceChange as Change;
    let bytes = crate::document_file::snapshot("../../docs/design/担当引継ぎ.flowbook".as_ref())?.1;
    let mut items = super::decode(&bytes)?;
    let item = items.first_mut().ok_or(Failure::Format)?;
    let rev = item.revision();
    let today = Day::parse("2026-12-20").ok_or(Failure::Format)?;
    let next = Day::parse("2027-01-15").ok_or(Failure::Format)?;
    assert!(item.maintenance().needs_check(today));
    let checked = item
        .clone()
        .maintain(rev, today, Change::Owner("調達"))
        .and_then(|b| b.maintain(rev, today, Change::Confirm("手順を確認", Some(next))))
        .and_then(|b| b.maintain(rev, today, Change::Owner("購買")))
        .ok_or(Failure::Maintenance)?;
    assert!(!checked.maintenance().needs_check(today));
    *item = checked
        .with_draft(item.current().clone())
        .and_then(|b| b.published("改訂"))
        .ok_or(Failure::Revision)?;
    assert!(
        item.clone()
            .maintain(rev, today, Change::Confirm("旧版", None))
            .is_none()
    );
    verify_saved(&items, rev, today, next)
}
#[cfg(test)]
fn verify_saved(
    items: &[flow_domain::Business],
    rev: flow_domain::RevisionId,
    today: Day,
    next: Day,
) -> Result<(), Failure> {
    let mut saved = super::encode(items)?;
    let loaded = super::decode(&saved)?;
    assert_eq!(loaded, items);
    let plan = loaded[0].maintenance();
    assert!(plan.needs_check(today));
    assert_eq!(plan.owner(), "購買");
    assert_eq!(plan.due(), Some(next));
    assert!(plan.records().is_empty());
    let old = loaded[0]
        .version(rev)
        .ok_or(Failure::Revision)?
        .maintenance();
    assert_eq!(old.records()[0].owner(), "調達");
    assert_eq!(old.records()[0].next(), Some(next));
    let pos = saved
        .windows(10)
        .position(|d| d == b"2027-01-15")
        .ok_or(Failure::Format)?;
    saved[pos + 5] = b'9';
    assert_eq!(super::decode(&saved), Err(Failure::Format));
    Ok(())
}
