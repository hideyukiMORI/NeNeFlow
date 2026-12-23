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

// 折りたたまれ、他の表示先がない呼出先だけは図形なしで参照を保持できる。
fn complete_diagram(p: &Process) -> bool {
    if p.nodes().iter().all(|n| n.bounds().is_some())
        && p.flows().iter().all(|f| f.layout().is_some())
    {
        return true;
    }
    use alloc::collections::BTreeSet;
    let mut hidden: BTreeSet<_> = p
        .nodes()
        .iter()
        .filter(|n| n.collapsed() && n.bounds().is_some())
        .filter_map(flow_domain::FlowNode::called_element)
        .collect();
    if hidden.is_empty() {
        return false;
    }
    for n in p.nodes() {
        if let Some(owner) = n.process_scope()
            && n.bounds().is_some()
        {
            hidden.remove(owner);
        }
        if let Some(key) = n.called_element()
            && !n.collapsed()
        {
            hidden.remove(key);
        }
    }
    let missing: BTreeSet<_> = p
        .nodes()
        .iter()
        .filter(|n| n.bounds().is_none())
        .map(flow_domain::FlowNode::id)
        .collect();
    p.nodes()
        .iter()
        .filter(|n| n.bounds().is_none())
        .all(|n| !n.internal_pool() && n.process_scope().is_some_and(|s| hidden.contains(s)))
        && p.flows().iter().all(|f| {
            let a = missing.contains(f.source());
            let b = missing.contains(f.target());
            if a || b {
                a && b && !f.is_message() && f.layout().is_none()
            } else {
                f.layout().is_some()
            }
        })
}

/// 同名保存の資格と、別名での取り込み可否を切り分ける。
pub(crate) fn inspect(bytes: &[u8]) -> Result<(Process, DocumentAccess), Failure> {
    let process = parse(bytes)?;
    if !process.diagrams().all(complete_diagram) {
        return Err(Failure::MissingDiagram);
    }
    let limit = match Output::encode(&process) {
        Ok(encoded) if encoded == bytes => return Ok((process, DocumentAccess::Native)),
        Ok(encoded) => {
            // 最後の参照を消しても宣言は編集対象。空の図面と平面は verify で照合する。
            if !process.has_drawing()
                && !process.can_manage_stores()
                && !(process.can_assign_items() && process.item_types().next().is_some())
            {
                return Err(Failure::MissingDiagram);
            }
            match external::verify(bytes, &encoded) {
                Ok(()) if parse(&encoded)? == process => {
                    return Ok((process, DocumentAccess::Import));
                }
                Ok(()) => return Err(Failure::RoundTripMismatch),
                Err(limit) => {
                    if !process.has_drawing() {
                        return Err(Failure::MissingDiagram);
                    }
                    limit
                }
            }
        }
        Err(Failure::UnsupportedFormat | Failure::ReviewOnly) => {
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
    if !process.has_drawing() {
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
