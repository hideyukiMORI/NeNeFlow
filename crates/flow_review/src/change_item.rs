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
        let mut fields = [None; 10];
        match row {
            FlowReview::OldOnly(_) | FlowReview::NewOnly(_) => {
                fields[0] = Some(ChangeKind::Pending)
            }
            FlowReview::Node(node) => {
                use crate::NodeReview;
                fields[0] = match node {
                    NodeReview::OldOnly(_)
                    | NodeReview::NewOnly(_)
                    | NodeReview::TypeConflict(..) => Some(ChangeKind::Pending),
                    NodeReview::Matched(old, new) => {
                        fields[2] = (old.parent() != new.parent()
                            || old.message_ref() != new.message_ref()
                            || old.timer() != new.timer())
                        .then_some(ChangeKind::Pending);
                        fields[1] = (old.bounds() != new.bounds()
                            || old.collapsed() != new.collapsed()
                            || old.label_bounds() != new.label_bounds())
                        .then_some(ChangeKind::Layout);
                        (old.name() != new.name()).then_some(ChangeKind::Name)
                    }
                };
            }
            FlowReview::Matched(pair) => {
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
                fields[8] =
                    (pair.old_flow().name() != pair.new_flow().name()).then_some(ChangeKind::Name);
                fields[9] = match pair.changes() {
                    ChangeSet::Unchanged | ChangeSet::ConditionOnly => None,
                    ChangeSet::LayoutOnly | ChangeSet::ConditionAndLayout => {
                        Some(ChangeKind::Layout)
                    }
                };
            }
        }
        fields
            .into_iter()
            .flatten()
            .map(move |kind| Self { kind, row })
    }
}

fn conditional_gateway(source: &FlowSource) -> bool {
    match source {
        FlowSource::Node(_) => false,
        FlowSource::Branch { .. } => true,
    }
}
