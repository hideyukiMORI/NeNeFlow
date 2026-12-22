use crate::ReviewReport;
use crate::{DocumentationOwner, NodeReview};
use crate::{FlowReview, MatchedFlow, Origin, ReviewRejection};
use alloc::collections::BTreeMap;
use flow_domain::{ElementId, Process};

/// 経路、対応ノード、説明文、注釈と関連の比較。未対応要素の一致を示さない。
pub fn review_flows<'a>(
    request: &crate::ReviewRequest,
    old: &'a Process,
    new: &'a Process,
    origin: Origin,
) -> Result<ReviewReport<'a>, ReviewRejection> {
    check_request(request)?;
    match origin {
        Origin::Unconfirmed => return Err(ReviewRejection::UnconfirmedOrigin),
        Origin::ConfirmedSame => {}
    }
    let before = old.id().ok_or(ReviewRejection::MissingProcessId)?;
    let after = new.id().ok_or(ReviewRejection::MissingProcessId)?;
    if before != after {
        return Err(ReviewRejection::DifferentProcess);
    }
    let mut rows = BTreeMap::new();
    for flow in old.flows() {
        check_request(request)?;
        if rows.insert(flow.id(), FlowReview::OldOnly(flow)).is_some() {
            return Err(ReviewRejection::DuplicateFlowId);
        }
    }
    for flow in new.flows() {
        check_request(request)?;
        let row = match rows.remove(flow.id()) {
            Some(FlowReview::OldOnly(previous)) => FlowReview::Matched(MatchedFlow::pair(
                previous,
                flow,
                old.expression_language(),
                new.expression_language(),
            )),
            None => FlowReview::NewOnly(flow),
            Some(
                FlowReview::Matched(_)
                | FlowReview::NewOnly(_)
                | FlowReview::Node(_)
                | FlowReview::Annotation { .. }
                | FlowReview::Documentation { .. },
            ) => {
                return Err(ReviewRejection::DuplicateFlowId);
            }
        };
        rows.insert(flow.id(), row);
    }
    let report = ReviewReport::new(
        with_notes(
            request,
            (old, new),
            before,
            rows.into_values().chain(
                nodes(request, old, new)?
                    .into_values()
                    .map(FlowReview::Node),
            ),
        )?,
        old.comparison_limits(),
        new.comparison_limits(),
    );
    check_request(request)?;
    Ok(report)
}

fn with_notes<'a>(
    request: &crate::ReviewRequest,
    (old, new): (&'a Process, &'a Process),
    id: &'a ElementId,
    rows: impl Iterator<Item = FlowReview<'a>>,
) -> Result<alloc::boxed::Box<[FlowReview<'a>]>, ReviewRejection> {
    let change = |owner: DocumentationOwner<'a>| {
        let a = old.documentation(owner.id());
        let b = new.documentation(owner.id());
        (a != b).then_some(FlowReview::Documentation {
            owner,
            old: a,
            new: b,
        })
    };
    let mut result = alloc::vec::Vec::new();
    result.extend(change(DocumentationOwner::Process(id)));
    for row in rows {
        check_request(request)?;
        let note = owner_of(&row).and_then(change);
        result.push(row);
        result.extend(note);
    }
    crate::AnnotationValue::append_changes(request, old, new, &mut result)?;
    Ok(result.into_boxed_slice())
}

fn owner_of<'a>(row: &FlowReview<'a>) -> Option<DocumentationOwner<'a>> {
    match row {
        FlowReview::Node(NodeReview::Matched(a, b, ..)) if a.parent() == b.parent() => {
            Some(DocumentationOwner::Node(a.id()))
        }
        FlowReview::Matched(pair)
            if pair.old_flow().is_message() == pair.new_flow().is_message()
                && pair.old_flow().parent() == pair.new_flow().parent() =>
        {
            Some(DocumentationOwner::Flow(pair.old_flow().id()))
        }
        FlowReview::Matched(_)
        | FlowReview::OldOnly(_)
        | FlowReview::NewOnly(_)
        | FlowReview::Node(_)
        | FlowReview::Annotation { .. }
        | FlowReview::Documentation { .. } => None,
    }
}

fn nodes<'a>(
    request: &crate::ReviewRequest,
    old: &'a Process,
    new: &'a Process,
) -> Result<BTreeMap<&'a ElementId, NodeReview<'a>>, ReviewRejection> {
    let mut rows = BTreeMap::new();
    let before = crate::LaneAssignment::lookup(old);
    let after = crate::LaneAssignment::lookup(new);
    for node in old.nodes() {
        check_request(request)?;
        if rows.insert(node.id(), NodeReview::OldOnly(node)).is_some() {
            return Err(ReviewRejection::DuplicateNodeId);
        }
    }
    for node in new.nodes() {
        check_request(request)?;
        let row = match rows.remove(node.id()) {
            Some(NodeReview::OldOnly(previous)) if previous.kind() == node.kind() => {
                NodeReview::Matched(previous, node, before(previous), after(node))
            }
            Some(NodeReview::OldOnly(previous)) => NodeReview::TypeConflict(previous, node),
            None => NodeReview::NewOnly(node),
            Some(
                NodeReview::Matched(..) | NodeReview::NewOnly(_) | NodeReview::TypeConflict(..),
            ) => return Err(ReviewRejection::DuplicateNodeId),
        };
        rows.insert(node.id(), row);
    }
    Ok(rows)
}

pub(crate) fn check_request(request: &crate::ReviewRequest) -> Result<(), ReviewRejection> {
    if request.is_cancelled() {
        return Err(ReviewRejection::Cancelled);
    }
    Ok(())
}
