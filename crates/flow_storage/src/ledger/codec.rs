use super::{Business, BusinessId, Failure};
use crate::{input_pair::MAX_BYTES, read_bpmn, write_bpmn};
use alloc::vec::Vec;
const SIGNATURE: &[u8] = b"NeNeFlowBook\n";
const VERSION: u32 = 4;
mod guides;
mod maintenance;
pub(super) fn next_id(len: usize) -> Result<BusinessId, Failure> {
    u32::try_from(len + 1)
        .ok()
        .and_then(BusinessId::new)
        .ok_or(Failure::Size)
}
fn field(out: &mut Vec<u8>, value: &[u8]) -> Result<(), Failure> {
    if out.len() + value.len() + 4 > MAX_BYTES {
        return Err(Failure::Size);
    }
    out.extend_from_slice(&(value.len() as u32).to_le_bytes());
    out.extend_from_slice(value);
    Ok(())
}
pub(super) fn encode(entries: &[Business]) -> Result<Vec<u8>, Failure> {
    let mut out = SIGNATURE.to_vec();
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    for entry in entries {
        out.extend_from_slice(&entry.id().number().to_le_bytes());
        out.extend_from_slice(&entry.revision().number().to_le_bytes());
        field(&mut out, entry.name().as_bytes())?;
        for version in entry.revisions() {
            if version.id().number() > 1 {
                field(&mut out, version.reason().as_bytes())?;
            }
            let diagram = write_bpmn(version.process()).map_err(|_| Failure::Format)?;
            field(&mut out, &diagram)?;
            guides::encode(&mut out, version)?;
            maintenance::encode(&mut out, version.maintenance())?;
        }
        let draft = entry
            .draft()
            .map(write_bpmn)
            .transpose()
            .map_err(|_| Failure::Format)?;
        field(&mut out, draft.as_deref().unwrap_or(&[]))?;
        out.extend_from_slice(&(entry.pending().len() as u32).to_le_bytes());
        for (rev, id) in entry.pending() {
            out.extend_from_slice(&rev.number().to_le_bytes());
            field(&mut out, id.as_str().as_bytes())?;
        }
    }
    Ok(out)
}

pub(super) fn number(data: &mut &[u8]) -> Result<u32, Failure> {
    let (value, rest) = data.split_first_chunk::<4>().ok_or(Failure::Format)?;
    *data = rest;
    Ok(u32::from_le_bytes(*value))
}
fn take<'a>(data: &mut &'a [u8]) -> Result<&'a [u8], Failure> {
    let len = number(data)? as usize;
    let (value, rest) = data.split_at_checked(len).ok_or(Failure::Format)?;
    *data = rest;
    Ok(value)
}
fn text<'a>(data: &mut &'a [u8]) -> Result<&'a str, Failure> {
    core::str::from_utf8(take(data)?).map_err(|_| Failure::Format)
}
fn details(data: &mut &[u8], format: u32, item: Business) -> Result<Business, Failure> {
    let item = guides::load(data, format, item)?;
    if format < 4 {
        return Ok(item);
    }
    Ok(item.with_maintenance(maintenance::load(data)?))
}
fn entry(data: &mut &[u8], id: BusinessId, format: u32) -> Result<Business, Failure> {
    let business = number(data)?;
    let count = number(data)?;
    if business != id.number() || count == 0 || (format == 1 && count != 1) {
        return Err(Failure::Format);
    }
    let name = core::str::from_utf8(take(data)?).map_err(|_| Failure::Format)?;
    let current = read_bpmn(take(data)?).map_err(|_| Failure::Format)?;
    let mut item = Business::first(id, name, current)
        .filter(|b| b.name() == name)
        .ok_or(Failure::Format)?;
    item = details(data, format, item)?;
    for _ in 1..count {
        let reason = core::str::from_utf8(take(data)?).map_err(|_| Failure::Format)?;
        if reason.trim() != reason {
            return Err(Failure::Format);
        }
        let diagram = read_bpmn(take(data)?).map_err(|_| Failure::Format)?;
        item = item
            .with_draft(diagram)
            .and_then(|b| b.published(reason))
            .ok_or(Failure::Format)?;
        item = details(data, format, item)?;
    }
    let payload = take(data)?;
    if !payload.is_empty() {
        item = item
            .with_draft(read_bpmn(payload).map_err(|_| Failure::Format)?)
            .ok_or(Failure::Format)?;
    }
    guides::pending(data, format, item)
}
pub(super) fn decode(bytes: &[u8]) -> Result<Vec<Business>, Failure> {
    let mut data = bytes.strip_prefix(SIGNATURE).ok_or(Failure::Format)?;
    let version = number(&mut data)?;
    if !matches!(version, 1..=VERSION) {
        return Err(Failure::Version);
    }
    let count = number(&mut data)?;
    let mut entries = Vec::new();
    for _ in 0..count {
        entries.push(entry(&mut data, next_id(entries.len())?, version)?);
    }
    if !data.is_empty() {
        return Err(Failure::Format);
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DocumentFile;
    #[test]
    fn ledger_rejects_unknown_schema_truncation_and_duplicate_id() -> Result<(), Failure> {
        let p = DocumentFile::open("fixtures/draft-v1.bpmn".as_ref())?
            .process()
            .clone();
        let a = Business::first(next_id(0)?, "申請", p.clone()).ok_or(Failure::Name)?;
        let b = Business::first(next_id(1)?, "申請", p).ok_or(Failure::Name)?;
        let bytes = encode(&[a.clone(), b.clone()])?;
        assert_eq!(decode(&bytes)?, [a.clone(), b]);
        let mut version = bytes.clone();
        version[SIGNATURE.len()] = 5;
        assert_eq!(decode(&version), Err(Failure::Version));
        assert!(decode(&encode(&[a.clone(), a])?).is_err());
        assert!(decode(&bytes[..bytes.len() - 1]).is_err());
        let mut bad = bytes;
        bad.push(1);
        assert!(decode(&bad).is_err());
        Ok(())
    }
}

#[test]
fn guide_migrates_v2_and_reloads_pending_and_resolved_references() -> Result<(), Failure> {
    use flow_domain::{Guide, GuideChange as Change};
    let bytes = crate::document_file::snapshot("../../docs/design/改訂履歴.flowbook".as_ref())?.1;
    let mut entries = decode(&bytes)?;
    let business = entries.remove(0);
    let rev = business.revision();
    let key = (rev, business.current().nodes()[1].id().clone());
    let path = r"C:\規程\承認.pdf";
    let item = business
        .change_guide(rev, Change::Document(&key.1, path))
        .and_then(|b| b.published("担当確認"))
        .ok_or(Failure::Guide)?;
    let encoded = encode(&[item.clone(), entries.remove(0)])?;
    let reopened = decode(&encoded)?.remove(0);
    assert_eq!(reopened, item);
    assert!(reopened.pending().contains(&key));
    let current = reopened.revision();
    let b = reopened
        .change_guide(current, Change::Transfer(&key, &key.1))
        .ok_or(Failure::Guide)?;
    let bytes = encode(&[b])?;
    let stored = decode(&bytes)?.remove(0);
    assert!(stored.pending().is_empty());
    assert_eq!(
        stored.guide(&(current, key.1.clone())).map(Guide::path),
        Some(path)
    );
    assert_eq!(stored.guide(&key).map(Guide::path), Some(path));
    let mut invalid = encoded;
    invalid[SIGNATURE.len()] = 2;
    assert!(decode(&invalid).is_err());
    Ok(())
}
