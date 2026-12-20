use crate::{BpmnFailure as Failure, input_pair::MAX_BYTES, xml_boundary};
use alloc::vec::Vec;
use flow_domain::Process;

mod output;
use output::Output;

fn parse(bytes: &[u8]) -> Result<Process, Failure> {
    if bytes.len() > MAX_BYTES {
        return Err(Failure::TooLarge);
    }
    xml_boundary::parse(&|| false, bytes).map_err(Failure::Xml)
}

/// Flow 初版で欠落なく再現できる文書だけを編集用に返す。
pub fn read_bpmn(bytes: &[u8]) -> Result<Process, Failure> {
    let document = parse(bytes)?;
    if Output::encode(&document)? != bytes {
        return Err(Failure::UnsupportedFormat);
    }
    Ok(document)
}

/// ファイル操作を行わず、同じ XML 境界で全項目の復元を確認する。
pub fn write_bpmn(document: &Process) -> Result<Vec<u8>, Failure> {
    let bytes = Output::encode(document)?;
    if &parse(&bytes)? != document {
        return Err(Failure::RoundTripMismatch);
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests;
