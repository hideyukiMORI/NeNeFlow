use crate::{ChangeKind, FlowReview};
use flow_domain::{ChangeSet, FlowSource};

#[derive(Debug, PartialEq, Eq)]
pub struct ChangeItem<'row, 'data> {
    kind: ChangeKind,
    row: &'row FlowReview<'data>,
}

impl<'row, 'data> ChangeItem<'row, 'data> {
    pub fn kind(&self) -> ChangeKind {
        self.kind
    }
    pub fn row(&self) -> &'row FlowReview<'data> {
        self.row
    }

    pub(crate) fn project(row: &'row FlowReview<'data>) -> impl Iterator<Item = Self> {
        let mut fields = [None; 13];
        match row {
            FlowReview::OldOnly(_) | FlowReview::NewOnly(_) => {
                fields[0] = Some(ChangeKind::Pending)
            }
            FlowReview::Execution { .. } => fields[0] = Some(ChangeKind::Execution),
            FlowReview::Names(change) => fields[0] = Some(change.kind()),
            FlowReview::Property { .. } => fields[0] = Some(ChangeKind::Property),
            FlowReview::TaskIo { old, new, .. } => {
                fields[0] = Some(if old.is_some() && new.is_some() {
                    ChangeKind::TaskIo
                } else {
                    ChangeKind::Pending
                });
            }
            FlowReview::DataLink { old, new, .. } => {
                [fields[0], fields[1]] = link_changes(*old, *new);
            }
            FlowReview::Data { old, new, .. } => {
                [fields[0], fields[1]] = crate::DataValue::changes(*old, *new);
            }
            FlowReview::Definition { old, new, .. } => {
                fields[0] = Some(definition_change(*old, *new))
            }
            FlowReview::Annotation { old, new, .. } => {
                fields[0] = Some(crate::AnnotationValue::kind(*old, *new))
            }
            FlowReview::Documentation { .. } => fields[0] = Some(ChangeKind::Documentation),
            FlowReview::Node(node) => {
                use crate::NodeReview;
                fields[0] = match node {
                    NodeReview::OldOnly(_)
                    | NodeReview::NewOnly(_)
                    | NodeReview::TypeConflict(..) => Some(ChangeKind::Pending),
                    NodeReview::Matched(old, new, before, after) => {
                        fields[3] =
                            (old.parent().is_none() && new.parent().is_none() && before != after)
                                .then_some(ChangeKind::Lane);
                        fields[2] = crate::node_change::NodeChange::between(old, new)
                            .next()
                            .map(|_| ChangeKind::Pending);
                        fields[1] = (old.bounds() != new.bounds()
                            || old.collapsed() != new.collapsed()
                            || old.pool_horizontal() != new.pool_horizontal()
                            || old.marker_visible() != new.marker_visible()
                            || old.label_bounds() != new.label_bounds())
                        .then_some(ChangeKind::Layout);
                        (old.name() != new.name()).then_some(ChangeKind::Name)
                    }
                };
            }
            FlowReview::Matched(pair) => matched_fields(pair, &mut fields),
        }
        fields
            .into_iter()
            .flatten()
            .map(move |kind| Self { kind, row })
    }
}

fn definition_change(
    old: Option<flow_domain::DefinitionValue<'_>>,
    new: Option<flow_domain::DefinitionValue<'_>>,
) -> ChangeKind {
    match (old, new) {
        (Some(a), Some(b)) if core::mem::discriminant(&a) == core::mem::discriminant(&b) => {
            ChangeKind::Definition
        }
        (Some(_), Some(_)) | (None, None) | (None, Some(_)) | (Some(_), None) => {
            ChangeKind::Pending
        }
    }
}

fn link_changes(
    old: Option<&flow_domain::DataLink>,
    new: Option<&flow_domain::DataLink>,
) -> [Option<ChangeKind>; 2] {
    match (old, new) {
        (Some(a), Some(b)) if a.input == b.input => [
            (a.task != b.task || a.data != b.data || a.slot != b.slot)
                .then_some(ChangeKind::DataLink),
            (a.layout != b.layout).then_some(ChangeKind::Layout),
        ],
        (Some(_), Some(_)) | (None, Some(_)) | (Some(_), None) | (None, None) => {
            [Some(ChangeKind::Pending), None]
        }
    }
}

fn conditional_gateway(source: &FlowSource) -> bool {
    match source {
        FlowSource::Node(_) | FlowSource::ActivityDefault(_) => false,
        FlowSource::Branch { .. } => true,
    }
}

fn matched_fields(pair: &crate::MatchedFlow<'_>, fields: &mut [Option<ChangeKind>; 13]) {
    fields[0] = pair.condition_changed().then_some(ChangeKind::Condition);
    fields[1] = (pair.explicit_language_changed() || pair.effective_language_changed())
        .then_some(ChangeKind::Language);
    fields[2] = pair.source_changed().then_some(ChangeKind::Source);
    fields[3] = (conditional_gateway(pair.old_flow().origin())
        != conditional_gateway(pair.new_flow().origin()))
    .then_some(ChangeKind::SourceType);
    fields[4] = pair.target_changed().then_some(ChangeKind::Target);
    if let Some(branch) = pair.branch_change() {
        fields[5] = branch
            .default_changed()
            .then_some(ChangeKind::DefaultBranch);
        fields[6] = branch
            .document_order_changed()
            .then_some(ChangeKind::DocumentOrder);
        fields[7] = branch
            .outgoing_order_changed()
            .then_some(ChangeKind::OutgoingOrder);
    }
    fields[8] = (pair.old_flow().name() != pair.new_flow().name()).then_some(ChangeKind::Name);
    fields[10] = (pair.old_flow().immediate() != pair.new_flow().immediate())
        .then_some(ChangeKind::Immediate);
    fields[11] = (pair.old_flow().condition_id() != pair.new_flow().condition_id())
        .then_some(ChangeKind::ConditionId);
    fields[12] = (pair.old_flow().message_ref() != pair.new_flow().message_ref())
        .then_some(ChangeKind::MessageRef);
    fields[9] = match pair.changes() {
        ChangeSet::Unchanged | ChangeSet::ConditionOnly => None,
        ChangeSet::LayoutOnly | ChangeSet::ConditionAndLayout => Some(ChangeKind::Layout),
    };
}
