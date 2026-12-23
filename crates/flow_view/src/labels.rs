use crate::element_key::ElementKey;
use crate::mark::Mark;
use alloc::collections::BTreeMap;
type Ranges = [Option<(usize, usize)>; 2];
use flow_review::{FlowReview, NodeReview, ReviewReport};

pub(super) struct Labels<'a>(BTreeMap<ElementKey<'a>, Ranges>);

impl<'a> Labels<'a> {
    pub(super) fn empty() -> Self {
        Self(BTreeMap::new())
    }
    pub(super) fn new(report: &'a ReviewReport<'_>) -> Self {
        let mut labels = Self::empty();
        for (slot, mode) in [
            flow_review::LayoutVisibility::Visible,
            flow_review::LayoutVisibility::Hidden,
        ]
        .into_iter()
        .enumerate()
        {
            for (i, item) in report.visible_changes(mode).enumerate() {
                let id = match item.row() {
                    FlowReview::OldOnly(f) | FlowReview::NewOnly(f) => ElementKey::Flow(f.id()),
                    FlowReview::Matched(pair) => ElementKey::Flow(pair.old_flow().id()),
                    FlowReview::TaskIo { id, .. } | FlowReview::Property { task: id, .. } => {
                        ElementKey::Node(id)
                    }
                    FlowReview::Execution { .. }
                    | FlowReview::Names(_)
                    | FlowReview::DataLink { .. }
                    | FlowReview::Data { .. }
                    | FlowReview::Definition { .. }
                    | FlowReview::Annotation { .. } => continue,
                    FlowReview::Documentation { owner, .. } => match owner {
                        flow_review::DocumentationOwner::Process(_) => continue,
                        flow_review::DocumentationOwner::Node(id) => ElementKey::Node(id),
                        flow_review::DocumentationOwner::Flow(id) => ElementKey::Flow(id),
                    },
                    FlowReview::Node(node) => match node {
                        NodeReview::OldOnly(n)
                        | NodeReview::NewOnly(n)
                        | NodeReview::Matched(n, ..)
                        | NodeReview::TypeConflict(n, _) => ElementKey::Node(n.id()),
                    },
                };
                let numbers = labels.0.entry(id).or_insert([None, None]);
                let range = numbers[slot].get_or_insert((i + 1, i + 1));
                range.1 = i + 1;
            }
        }
        labels
    }
    pub(super) fn numbers(&self, id: ElementKey<'_>) -> [Mark; 2] {
        self.0
            .get(&id)
            .copied()
            .unwrap_or([None, None])
            .map(Mark::new)
    }
}

#[test]
fn task_io_numbers_follow_their_own_node() -> Result<(), flow_domain::InvalidId> {
    use alloc::{string::ToString, vec};
    use flow_domain::{
        Bounds, ElementId, FlowNode, IoParameter, IoSet, IoSpecification, NodeKind, Process,
    };
    use flow_review::{Origin, ReviewSession, review_flows};
    let process = ElementId::parse("P")?;
    let task = ElementId::parse("A")?;
    let next = ElementId::parse("B")?;
    let field = ElementId::parse("field")?;
    let property = ElementId::parse("property")?;
    let model = |name: &str, x: f64| {
        let mut node = FlowNode::new(task.clone(), NodeKind::Task, Some(name.into()));
        if let Ok(bounds) = Bounds::new(x, 0., 80., 60.) {
            node = node.with_bounds(bounds);
        }
        let item = IoParameter {
            subject: None,
            id: field.clone(),
            name: Some(name.into()),
            collection: None,
            state: None,
        };
        let empty = IoSet::new(None, None);
        let inputs = IoSet {
            members: vec![field.clone()],
            ..empty.clone()
        };
        let spec = IoSpecification::new(None, (vec![item], vec![inputs]), (vec![], vec![empty]));
        Process::new(Some(process.clone()), None, vec![])
            .with_nodes(vec![
                node,
                FlowNode::new(next.clone(), NodeKind::Task, Some(name.into())),
            ])
            .with_task_io(spec.into_iter().map(|s| (task.clone(), s)).collect())
            .with_properties(BTreeMap::from([(
                task.clone(),
                vec![flow_domain::DataProperty {
                    subject: None,
                    id: property.clone(),
                    name: Some(name.into()),
                    state: None,
                }],
            )]))
    };
    let old = model("申請", 0.);
    let new = model("承認", 20.);
    let mut session = ReviewSession::<(), ()>::empty();
    assert!(
        review_flows(&session.begin(), &old, &new, Origin::ConfirmedSame).is_ok_and(|report| {
            let labels = Labels::new(&report);
            let numbers = |id| {
                labels
                    .numbers(ElementKey::Node(id))
                    .map(|m| m.label().to_string())
            };
            numbers(&task) == ["1–4", "1–3"] && numbers(&next) == ["5", "4"]
        })
    );
    Ok(())
}

#[test]
fn layout_filter_renumbers_following_nodes() -> Result<(), flow_domain::InvalidId> {
    use alloc::string::ToString;
    use flow_domain::{Bounds, ElementId, FlowNode, NodeKind, Process};
    use flow_review::{Origin, ReviewSession, review_flows};
    let process = ElementId::parse("p")?;
    let first = ElementId::parse("first")?;
    let next = ElementId::parse("next")?;
    let model = |name: &str, x: f64| {
        let mut node = FlowNode::new(first.clone(), NodeKind::Task, Some(name.into()));
        if let Ok(bounds) = Bounds::new(x, 0., 40., 20.) {
            node = node.with_bounds(bounds);
        }
        Process::new(Some(process.clone()), None, alloc::vec![]).with_nodes(alloc::vec![
            node,
            FlowNode::new(next.clone(), NodeKind::Task, Some(name.into()))
        ])
    };
    let old = model("申請", 0.);
    let new = model("申請書", 20.);
    let mut session = ReviewSession::<(), ()>::empty();
    let request = session.begin();
    assert!(
        review_flows(&request, &old, &new, Origin::ConfirmedSame).is_ok_and(|report| {
            let labels = Labels::new(&report);
            labels
                .numbers(ElementKey::Node(&first))
                .map(|m| m.label().to_string())
                == ["1–2", "1"]
                && labels
                    .numbers(ElementKey::Node(&next))
                    .map(|m| m.label().to_string())
                    == ["3", "2"]
                && labels
                    .numbers(ElementKey::Flow(&first))
                    .map(|m| m.label().to_string())
                    == ["", ""]
        })
    );
    Ok(())
}

#[test]
fn documentation_numbers_follow_node_and_skip_process_shape() -> Result<(), flow_domain::InvalidId>
{
    use alloc::string::ToString;
    use flow_domain::{Bounds, Documentation, ElementId, FlowNode, NodeKind, Process};
    use flow_review::{Origin, ReviewSession, review_flows};
    let process = ElementId::parse("p")?;
    let id = ElementId::parse("submit")?;
    let model = |name: &str, x: f64| {
        let mut node = FlowNode::new(id.clone(), NodeKind::Task, Some(name.into()));
        if let Ok(bounds) = Bounds::new(x, 0., 40., 20.) {
            node = node.with_bounds(bounds);
        }
        let notes = alloc::vec![Documentation {
            id: None,
            explicit_plain: false,
            text: name.into()
        }];
        Process::new(Some(process.clone()), None, alloc::vec![])
            .with_nodes(alloc::vec![node])
            .with_documentation(BTreeMap::from([
                (process.clone(), notes.clone()),
                (id.clone(), notes),
            ]))
    };
    let old = model("申請", 0.);
    let new = model("再申請", 20.);
    let mut session = ReviewSession::<(), ()>::empty();
    assert!(
        review_flows(&session.begin(), &old, &new, Origin::ConfirmedSame).is_ok_and(|report| {
            let labels = Labels::new(&report);
            labels
                .numbers(ElementKey::Node(&id))
                .map(|m| m.label().to_string())
                == ["2–4", "2–3"]
                && labels
                    .numbers(ElementKey::Node(&process))
                    .map(|m| m.label().to_string())
                    == ["", ""]
        })
    );
    Ok(())
}
