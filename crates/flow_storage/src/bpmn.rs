use crate::{BpmnFailure as Failure, input_pair::MAX_BYTES, xml_boundary};
use alloc::vec::Vec;
use flow_domain::Process;

mod external;
mod output;
use crate::{DocumentAccess, ImportLimit};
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

/// 同名保存の資格と、別名での取り込み可否を切り分ける。
pub(crate) fn inspect(bytes: &[u8]) -> Result<(Process, DocumentAccess), Failure> {
    let process = parse(bytes)?;
    if process.nodes().iter().any(|n| n.bounds().is_none())
        || process.flows().iter().any(|f| f.layout().is_none())
    {
        return Err(Failure::MissingDiagram);
    }
    let limit = match Output::encode(&process) {
        Ok(encoded) if encoded == bytes => return Ok((process, DocumentAccess::Native)),
        Ok(encoded) => {
            if process.nodes().is_empty() && process.lanes().is_empty() {
                return Err(Failure::MissingDiagram);
            }
            match external::verify(bytes, &encoded) {
                Ok(()) if parse(&encoded)? == process => {
                    return Ok((process, DocumentAccess::Import));
                }
                Ok(()) => return Err(Failure::RoundTripMismatch),
                Err(limit) => limit,
            }
        }
        Err(Failure::UnsupportedFormat) => {
            let limits = process.limits();
            if limits.extensions() > 0 {
                ImportLimit::Extension
            } else if limits.unsupported_diagram() > 0 {
                ImportLimit::Diagram
            } else {
                ImportLimit::Structure
            }
        }
        Err(Failure::InvalidId | Failure::Edit(_)) => ImportLimit::EditRules,
        Err(other) => return Err(other),
    };
    if process.nodes().is_empty() && process.lanes().is_empty() {
        return Err(Failure::UnsupportedFormat);
    }
    Ok((process.into_review_only(), DocumentAccess::ReadOnly(limit)))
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
