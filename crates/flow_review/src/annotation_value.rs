use crate::{ChangeKind, FlowReview, ReviewRejection, ReviewRequest};
use alloc::{collections::BTreeMap, vec::Vec};
use flow_domain::{Artifact, ElementId, Process};

/// 図上の注釈と関連から比較に必要な属性だけを借りる。座標や折れ点は含めない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnnotationValue<'a> {
    Text {
        parent: Option<&'a ElementId>,
        text: Option<&'a str>,
        explicit_plain: bool,
    },
    Link {
        parent: Option<&'a ElementId>,
        source: &'a ElementId,
        target: &'a ElementId,
        explicit_none: bool,
    },
}

impl<'a> AnnotationValue<'a> {
    fn project(item: &'a Artifact) -> Option<Self> {
        let parent = item.parent();
        match item {
            Artifact::Group { .. } => None,
            Artifact::Annotation {
                text,
                explicit_plain,
                ..
            } => Some(Self::Text {
                parent,
                text: text.as_deref(),
                explicit_plain: *explicit_plain,
            }),
            Artifact::Association {
                source,
                target,
                explicit_none,
                ..
            } => Some(Self::Link {
                parent,
                source,
                target,
                explicit_none: *explicit_none,
            }),
        }
    }

    pub(crate) fn kind(old: Option<Self>, new: Option<Self>) -> ChangeKind {
        match (old, new) {
            (Some(Self::Text { parent: a, .. }), Some(Self::Text { parent: b, .. }))
            | (Some(Self::Link { parent: a, .. }), Some(Self::Link { parent: b, .. })) => {
                if a == b {
                    ChangeKind::Annotation
                } else {
                    ChangeKind::Pending
                }
            }
            (Some(Self::Text { .. }), Some(Self::Link { .. }))
            | (Some(Self::Link { .. }), Some(Self::Text { .. }))
            | (None, None)
            | (None, Some(_))
            | (Some(_), None) => ChangeKind::Pending,
        }
    }

    pub(crate) fn append_changes(
        request: &ReviewRequest,
        old: &'a Process,
        new: &'a Process,
        rows: &mut Vec<FlowReview<'a>>,
    ) -> Result<(), ReviewRejection> {
        let mut index = BTreeMap::new();
        for (side, process) in [old, new].into_iter().enumerate() {
            for item in process.artifacts() {
                crate::review_flows::check_request(request)?;
                let Some(value) = Self::project(item) else {
                    continue;
                };
                let pair = index.entry(item.id()).or_insert([None, None]);
                if pair[side].replace(value).is_some() {
                    return Err(ReviewRejection::DuplicateAnnotationId);
                }
            }
        }
        for (id, [old, new]) in index {
            crate::review_flows::check_request(request)?;
            if old != new {
                rows.push(FlowReview::Annotation { id, old, new });
            }
        }
        Ok(())
    }
}
