use crate::NodeReview;
use crate::ReviewReport;
use crate::{FlowReview, MatchedFlow, Origin, ReviewRejection};
use alloc::collections::BTreeMap;
use flow_domain::{ElementId, Process};

/// 順序フローと対応ノードの比較。未対応要素の一致を示さない。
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
            Some(FlowReview::Matched(_) | FlowReview::NewOnly(_) | FlowReview::Node(_)) => {
                return Err(ReviewRejection::DuplicateFlowId);
            }
        };
        rows.insert(flow.id(), row);
    }
    let report = ReviewReport::new(
        rows.into_values()
            .chain(
                nodes(request, old, new)?
                    .into_values()
                    .map(FlowReview::Node),
            )
            .collect(),
        old.comparison_limits(),
        new.comparison_limits(),
    );
    check_request(request)?;
    Ok(report)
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

fn check_request(request: &crate::ReviewRequest) -> Result<(), ReviewRejection> {
    if request.is_cancelled() {
        return Err(ReviewRejection::Cancelled);
    }
    Ok(())
}
