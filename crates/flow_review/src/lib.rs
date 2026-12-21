#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod annotation_value;
pub use annotation_value::AnnotationValue;
mod layout_visibility;
pub use layout_visibility::LayoutVisibility;
mod change_item;
mod change_kind;
pub use change_item::ChangeItem;
pub use change_kind::ChangeKind;
mod branch_change;
pub use branch_change::BranchChange;
mod data_value;
pub use data_value::DataValue;
mod documentation_owner;
pub use documentation_owner::DocumentationOwner;
mod flow_review;
mod japanese_report;
mod lane_assignment;
mod matched_flow;
pub use lane_assignment::LaneAssignment;
mod name_review;
pub use name_review::NameReview;
mod node_change;
mod node_review;
mod origin;
pub use node_review::NodeReview;
mod completion;
mod report_lines;
mod review_flows;
mod review_report;
mod review_request;
mod review_session;
mod review_snapshot;
pub use completion::Completion;
pub use review_report::ReviewReport;
pub use review_request::ReviewRequest;
pub use review_session::ReviewSession;
pub use review_snapshot::ReviewSnapshot;
mod review_rejection;
use flow_domain::ChangeSet;
pub use flow_review::FlowReview;
pub use matched_flow::MatchedFlow;
pub use origin::Origin;
pub use review_flows::review_flows;
pub use review_rejection::ReviewRejection;

/// 条件の改訂一覧に載せるかどうか。図形だけの変更は別欄に残す。
pub fn includes_condition_change(change: &ChangeSet) -> bool {
    match change {
        ChangeSet::Unchanged | ChangeSet::LayoutOnly => false,
        ChangeSet::ConditionOnly | ChangeSet::ConditionAndLayout => true,
    }
}

#[cfg(test)]
mod tests;
