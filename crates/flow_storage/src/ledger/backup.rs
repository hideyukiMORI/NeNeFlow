use super::{Failure, Ledger, Path, Vec, check_extension, check_path, snapshot, store};
use crate::{
    document_file::{snapshot_limited, store_backup},
    input_pair::MAX_BYTES,
};

const MAGIC: &[u8] = b"NeNeFlowBackup\n";
const VERSION: u32 = 1;
const HEADER: usize = MAGIC.len() + 12;

pub(crate) const MAX_BACKUP: usize = MAX_BYTES + HEADER;
impl Ledger {
    pub fn backup(&self, path: &Path) -> Result<(), Failure> {
        check_backup(path)?;
        let (_guard, current) = snapshot(self.path())?;
        if current != self.bytes {
            return Err(Failure::ChangedSource);
        }
        let bytes = pack(&current)?;
        store_backup(path, &bytes)?;
        Ok(())
    }
    pub fn recover(source: &Path, destination: &Path) -> Result<Self, Failure> {
        check_backup(source)?;
        check_path(destination)?;
        let (_guard, bytes) = snapshot_limited(source, MAX_BACKUP)?;
        let payload = unpack(&bytes)?;
        let ledger = Self::from_bytes(destination, payload.to_vec())?;
        store(destination, &ledger.bytes, None, None)?;
        Ok(ledger)
    }
}
fn check_backup(path: &Path) -> Result<(), Failure> {
    check_extension(path, "flowbackup")
        .then_some(())
        .ok_or(Failure::BackupExtension)
}
fn pack(payload: &[u8]) -> Result<Vec<u8>, Failure> {
    if payload.len() > MAX_BYTES {
        return Err(Failure::Size);
    }
    let mut bytes = Vec::with_capacity(HEADER + payload.len());
    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&VERSION.to_le_bytes());
    bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&crc32(payload).to_le_bytes());
    bytes.extend_from_slice(payload);
    Ok(bytes)
}
fn unpack(bytes: &[u8]) -> Result<&[u8], Failure> {
    let mut header = bytes.strip_prefix(MAGIC).ok_or(Failure::DamagedBackup)?;
    if word(&mut header)? != VERSION {
        return Err(Failure::BackupVersion);
    }
    let size = word(&mut header)? as usize;
    let checksum = word(&mut header)?;
    if size > MAX_BYTES || size != header.len() || checksum != crc32(header) {
        return Err(Failure::DamagedBackup);
    }
    Ok(header)
}
fn word(data: &mut &[u8]) -> Result<u32, Failure> {
    super::codec::number(data).map_err(|_| Failure::DamagedBackup)
}

// CRC-32/ISO-HDLC。保管中の偶発的な破損を検出する。
fn crc32(bytes: &[u8]) -> u32 {
    const TABLE: [u32; 256] = crc_table();
    let mut crc = u32::MAX;
    for &byte in bytes {
        crc = (crc >> 8) ^ TABLE[(crc as u8 ^ byte) as usize];
    }
    !crc
}
const fn crc_table() -> [u32; 256] {
    let mut table = [0; 256];
    let mut n = 0;
    while n < 256 {
        let mut value = n as u32;
        let mut i = 0;
        while i < 8 {
            value = if value & 1 == 1 {
                (value >> 1) ^ 0xedb88320
            } else {
                value >> 1
            };
            i += 1;
        }
        table[n] = value;
        n += 1;
    }
    table
}

#[test]
fn backup_header_rejects_unknown_version_corruption_and_truncation() -> Result<(), Failure> {
    assert_eq!(crc32(b"123456789"), 0xcbf43926);
    let mut bytes = pack(b"abc")?;
    assert_eq!(unpack(&bytes)?, b"abc");
    for n in 0..bytes.len() {
        assert_eq!(unpack(&bytes[..n]), Err(Failure::DamagedBackup));
    }
    for i in [0, MAGIC.len() + 4, MAGIC.len() + 8, HEADER] {
        bytes[i] ^= 1;
        assert_eq!(unpack(&bytes), Err(Failure::DamagedBackup));
        bytes[i] ^= 1;
    }
    bytes[MAGIC.len()] = 2;
    assert_eq!(unpack(&bytes), Err(Failure::BackupVersion));
    Ok(())
}

#[test]
fn backup_valid_checksum_still_requires_a_supported_valid_book() -> Result<(), Failure> {
    let path = Path::new("../../docs/design/営業部.flowbook");
    let (_, mut bytes) = snapshot(path)?;
    let encoded = pack(&bytes)?;
    let legacy = Ledger::from_bytes(path, unpack(&encoded)?.to_vec())?;
    assert_eq!(legacy.entries(), Ledger::open(path)?.entries());
    let current = super::codec::encode(&legacy.entries())?;
    assert_eq!(super::codec::decode(&current)?, *legacy.entries());
    let index = b"NeNeFlowBook\n".len();
    bytes[index] = 255;
    let unknown = pack(&bytes)?;
    assert_eq!(
        Ledger::from_bytes(path, unpack(&unknown)?.to_vec()).err(),
        Some(Failure::Version)
    );
    let invalid = pack(b"not a ledger")?;
    assert_eq!(
        Ledger::from_bytes(path, unpack(&invalid)?.to_vec()).err(),
        Some(Failure::Format)
    );
    Ok(())
}
