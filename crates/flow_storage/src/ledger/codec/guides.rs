use super::{Business, Failure, Vec, field, number, take};
use alloc::collections::{BTreeMap, BTreeSet};
use flow_domain::{ElementId, Guide, Revision};

pub(super) fn encode(out: &mut Vec<u8>, version: &Revision) -> Result<(), Failure> {
    out.extend_from_slice(&(version.guides().len() as u32).to_le_bytes());
    for (key, guide) in version.guides() {
        field(out, key.as_str().as_bytes())?;
        field(out, guide.owner().as_bytes())?;
        field(out, guide.path().as_bytes())?;
    }
    Ok(())
}
fn text<'a>(data: &mut &'a [u8]) -> Result<&'a str, Failure> {
    core::str::from_utf8(take(data)?).map_err(|_| Failure::Format)
}
fn node(data: &mut &[u8]) -> Result<ElementId, Failure> {
    ElementId::parse(text(data)?).map_err(|_| Failure::Format)
}
pub(super) fn load(data: &mut &[u8], format: u32, item: Business) -> Result<Business, Failure> {
    if format < 3 {
        return Ok(item);
    }
    let count = number(data)?;
    if count == 0 {
        return Ok(item);
    }
    let mut map = BTreeMap::new();
    for _ in 0..count {
        let id = node(data)?;
        let owner = text(data)?;
        let path = text(data)?;
        if !path.is_empty() && !crate::manual::supported(path) {
            return Err(Failure::Format);
        }
        let guide = Guide::new(owner, path)
            .filter(|g| g.owner() == owner)
            .ok_or(Failure::Format)?;
        if map.insert(id, guide).is_some() {
            return Err(Failure::Format);
        }
    }
    item.with_guides(map).ok_or(Failure::Format)
}
pub(super) fn pending(data: &mut &[u8], format: u32, item: Business) -> Result<Business, Failure> {
    if format < 3 {
        return Ok(item);
    }
    let mut keys = BTreeSet::new();
    let revisions = item.revisions().map(Revision::id).collect::<Vec<_>>();
    for _ in 0..number(data)? {
        let index = number(data)?.checked_sub(1).ok_or(Failure::Format)?;
        let rev = revisions.get(index as usize).ok_or(Failure::Format)?;
        if !keys.insert((*rev, node(data)?)) {
            return Err(Failure::Format);
        }
    }
    item.with_pending(keys).ok_or(Failure::Format)
}
