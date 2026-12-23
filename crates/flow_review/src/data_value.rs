use crate::{ChangeKind, FlowReview, ReviewRejection, ReviewRequest};
use alloc::vec::Vec;
use flow_domain::{Bounds, DataItem, DataTarget, ElementId, LabelPosition, Process};

/// データ要素を業務上の参照と図上の配置に分けて照合する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataValue<'a> {
    pub(crate) name: Option<&'a str>,
    pub(crate) subject: Option<&'a ElementId>,
    pub(crate) collection: bool,
    pub(crate) state: Option<&'a flow_domain::DataState>,
    pub(crate) target: Option<&'a DataTarget>,
    pub(crate) bounds: Option<&'a Bounds>,
    pub(crate) label: Option<&'a LabelPosition>,
    pub(crate) style: Option<&'a ElementId>,
}

impl<'a> DataValue<'a> {
    fn project(item: &'a DataItem) -> Self {
        let (name, target) = match item {
            DataItem::Object { name, .. } => (name, None),
            DataItem::Reference { name, target, .. } => (name, Some(target)),
        };
        Self {
            name: name.as_deref(),
            subject: item.subject(),
            collection: item.is_collection(),
            state: item.state(),
            target,
            bounds: item.bounds(),
            label: item.label().and_then(|l| l.position.as_ref()),
            style: item.label().and_then(|l| l.style.as_ref()),
        }
    }

    pub(crate) fn changes(old: Option<Self>, new: Option<Self>) -> [Option<ChangeKind>; 2] {
        let (Some(a), Some(b)) = (old, new) else {
            return [Some(ChangeKind::Pending), None];
        };
        if a.target.map(DataTarget::is_object) != b.target.map(DataTarget::is_object) {
            return [Some(ChangeKind::Pending), None];
        }
        [
            (a.name != b.name
                || a.target != b.target
                || a.subject != b.subject
                || a.collection != b.collection
                || a.state != b.state)
                .then_some(ChangeKind::Data),
            (a.bounds != b.bounds || a.label != b.label || a.style != b.style)
                .then_some(ChangeKind::Layout),
        ]
    }

    pub(crate) fn append_changes(
        request: &ReviewRequest,
        old: &'a Process,
        new: &'a Process,
        rows: &mut Vec<FlowReview<'a>>,
    ) -> Result<(), ReviewRejection> {
        let sides = [old, new].map(|p| {
            p.data()
                .iter()
                .map(|item| Some((item.id(), Self::project(item))))
        });
        crate::review_flows::changed_pairs(
            request,
            sides,
            ReviewRejection::DuplicateDataId,
            |id, old, new| rows.push(FlowReview::Data { id, old, new }),
        )
    }
}
