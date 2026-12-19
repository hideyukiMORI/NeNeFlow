use crate::ReviewReport;
use crate::{FlowReview, MatchedFlow, Origin, ReviewRejection};
use alloc::collections::BTreeMap;
use flow_domain::Process;

/// 順序フローの比較。ノード図形や未対応要素の一致を示さない。
pub fn review_flows<'a>(
    old: &'a Process,
    new: &'a Process,
    origin: Origin,
) -> Result<ReviewReport<'a>, ReviewRejection> {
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
        if rows.insert(flow.id(), FlowReview::OldOnly(flow)).is_some() {
            return Err(ReviewRejection::DuplicateFlowId);
        }
    }
    for flow in new.flows() {
        let row = match rows.remove(flow.id()) {
            Some(FlowReview::OldOnly(previous)) => FlowReview::Matched(MatchedFlow::pair(
                previous,
                flow,
                old.expression_language(),
                new.expression_language(),
            )),
            None => FlowReview::NewOnly(flow),
            Some(FlowReview::Matched(_) | FlowReview::NewOnly(_)) => {
                return Err(ReviewRejection::DuplicateFlowId);
            }
        };
        rows.insert(flow.id(), row);
    }
    Ok(ReviewReport::new(
        rows.into_values().collect(),
        old.limits(),
        new.limits(),
    ))
}
