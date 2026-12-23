use crate::ReviewReport;
use crate::{DocumentationOwner, NodeReview};
use crate::{FlowReview, MatchedFlow, Origin, ReviewRejection};
use alloc::collections::BTreeMap;
use flow_domain::{ElementId, Process};

/// 経路、対応ノード、説明文、注釈・関連、データ、共通定義の比較。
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
    check_identity(request, old, new)?;
    let languages = (old.expression_language(), new.expression_language());
    let mut rows = page_rows(request, old, new, languages)?.into_vec();
    if old.diagrams().nth(1).is_some() || new.diagrams().nth(1).is_some() {
        check_owners(request, old, new)?;
        let mut pages: BTreeMap<_, _> = new.diagrams().skip(1).map(|p| (p.id(), p)).collect();
        for page in old.diagrams().skip(1) {
            check_request(request)?;
            let other = pages
                .remove(&page.id())
                .ok_or(ReviewRejection::DifferentProcess)?;
            rows.extend(page_rows(request, page, other, languages)?.into_vec());
        }
        if !pages.is_empty() {
            return Err(ReviewRejection::DifferentProcess);
        }
    }
    check_request(request)?;
    Ok(ReviewReport::new(
        rows.into_boxed_slice(),
        old.comparison_limits(),
        new.comparison_limits(),
        old,
    ))
}

fn check_owners(
    request: &crate::ReviewRequest,
    old: &Process,
    new: &Process,
) -> Result<(), ReviewRejection> {
    let mut owners = BTreeMap::new();
    for page in old.diagrams() {
        for id in page.page_ids() {
            check_request(request)?;
            owners.insert(id, page.id());
        }
    }
    for page in new.diagrams() {
        for id in page.page_ids() {
            check_request(request)?;
            if owners.get(id).is_some_and(|owner| *owner != page.id()) {
                return Err(ReviewRejection::DifferentOwner);
            }
        }
    }
    Ok(())
}

fn page_rows<'a>(
    request: &crate::ReviewRequest,
    old: &'a Process,
    new: &'a Process,
    languages: (Option<&'a str>, Option<&'a str>),
) -> Result<alloc::boxed::Box<[FlowReview<'a>]>, ReviewRejection> {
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
            Some(FlowReview::OldOnly(previous)) => {
                FlowReview::Matched(MatchedFlow::pair(previous, flow, languages.0, languages.1))
            }
            None => FlowReview::NewOnly(flow),
            Some(
                FlowReview::Matched(_)
                | FlowReview::NewOnly(_)
                | FlowReview::Node(_)
                | FlowReview::Names(_)
                | FlowReview::Execution { .. }
                | FlowReview::TaskIo { .. }
                | FlowReview::Property { .. }
                | FlowReview::DataLink { .. }
                | FlowReview::Data { .. }
                | FlowReview::Definition { .. }
                | FlowReview::Annotation { .. }
                | FlowReview::Documentation { .. },
            ) => {
                return Err(ReviewRejection::DuplicateFlowId);
            }
        };
        rows.insert(flow.id(), row);
    }
    with_notes(
        request,
        (old, new),
        rows.into_values().chain(
            nodes(request, old, new)?
                .into_values()
                .map(FlowReview::Node),
        ),
    )
}

fn check_identity(
    request: &crate::ReviewRequest,
    old: &Process,
    new: &Process,
) -> Result<(), ReviewRejection> {
    match (old.collaboration_scope(), new.collaboration_scope()) {
        (None, None) => {
            let before = old.id().ok_or(ReviewRejection::MissingProcessId)?;
            let after = new.id().ok_or(ReviewRejection::MissingProcessId)?;
            if before != after {
                return Err(ReviewRejection::DifferentProcess);
            }
        }
        (Some(a), Some(b)) => {
            if old.id().is_some()
                || new.id().is_some()
                || a.id() != b.id()
                || a.processes().keys().ne(b.processes().keys())
                || a.processes().len() < 2
            {
                return Err(ReviewRejection::DifferentCollaboration);
            }
            for (id, owner) in a.owners() {
                check_request(request)?;
                if b.owner(id).is_some_and(|other| other != owner) {
                    return Err(ReviewRejection::DifferentOwner);
                }
            }
        }
        (None, Some(_)) | (Some(_), None) => return Err(ReviewRejection::DifferentCollaboration),
    }
    Ok(())
}

fn with_notes<'a>(
    request: &crate::ReviewRequest,
    (old, new): (&'a Process, &'a Process),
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
    let processes = old.id().into_iter().chain(
        old.collaboration_scope()
            .into_iter()
            .flat_map(|scope| scope.processes().keys()),
    );
    for id in processes {
        check_request(request)?;
        result.extend(crate::NameReview::process(id, old, new).map(FlowReview::Names));
        let (before, after) = (old.execution_flag(id), new.execution_flag(id));
        if before != after {
            result.push(FlowReview::Execution {
                id,
                old: before,
                new: after,
            });
        }
        result.extend(change(DocumentationOwner::Process(id)));
    }
    result.extend(crate::NameReview::participant(old, new).map(FlowReview::Names));
    for row in rows {
        check_request(request)?;
        let note = owner_of(&row).and_then(change);
        let task = matched_task(&row);
        result.push(row);
        result.extend(note);
        if let Some(id) = task {
            result.extend(task_io_change(id, old, new));
            append_properties(request, (old, new), id, &mut result)?;
        }
    }
    crate::AnnotationValue::append_changes(request, old, new, &mut result)?;
    crate::DataValue::append_changes(request, old, new, &mut result)?;
    append_definitions_and_links(request, old, new, &mut result)?;
    Ok(result.into_boxed_slice())
}

fn append_properties<'a>(
    request: &crate::ReviewRequest,
    (old, new): (&'a Process, &'a Process),
    id: &'a ElementId,
    result: &mut alloc::vec::Vec<FlowReview<'a>>,
) -> Result<(), ReviewRejection> {
    let properties = [old, new].map(|p| {
        p.task_properties(id)
            .iter()
            .map(|item| Some((&item.id, item)))
    });
    changed_pairs(
        request,
        properties,
        ReviewRejection::DuplicateDataId,
        |_, a, b| {
            if (a.is_some() && b.is_some()) || (!old.is_review_only() && !new.is_review_only()) {
                result.push(FlowReview::Property {
                    task: id,
                    old: a,
                    new: b,
                });
            }
        },
    )
}

fn matched_task<'a>(row: &FlowReview<'a>) -> Option<&'a ElementId> {
    let FlowReview::Node(NodeReview::Matched(a, b, ..)) = row else {
        return None;
    };
    if !a.kind().is_task() || a.parent() != b.parent() || a.process_scope() != b.process_scope() {
        return None;
    }
    Some(a.id())
}

fn task_io_change<'a>(
    id: &'a ElementId,
    old: &'a Process,
    new: &'a Process,
) -> Option<FlowReview<'a>> {
    let (old, new) = (old.task_io(id), new.task_io(id));
    match (old, new) {
        (None, None) => None,
        (Some(x), Some(y)) if same_task_io(x, y) => None,
        (Some(_), Some(_)) | (None, Some(_)) | (Some(_), None) => {
            Some(FlowReview::TaskIo { id, old, new })
        }
    }
}

fn same_task_io(a: &flow_domain::IoSpecification, b: &flow_domain::IoSpecification) -> bool {
    let parameter = |p: &flow_domain::IoParameter| p.collection.unwrap_or(false);
    let same = |x: &[flow_domain::IoParameter], y: &[flow_domain::IoParameter]| {
        x.len() == y.len()
            && x.iter().zip(y).all(|(left, right)| {
                left.id == right.id
                    && left.name == right.name
                    && left.state == right.state
                    && left.subject == right.subject
                    && parameter(left) == parameter(right)
            })
    };
    a.id() == b.id()
        && a.input_sets() == b.input_sets()
        && a.output_sets() == b.output_sets()
        && same(a.inputs(), b.inputs())
        && same(a.outputs(), b.outputs())
}

fn append_definitions_and_links<'a>(
    request: &crate::ReviewRequest,
    old: &'a Process,
    new: &'a Process,
    result: &mut alloc::vec::Vec<FlowReview<'a>>,
) -> Result<(), ReviewRejection> {
    let definitions = [old, new].map(|process| {
        let (before, after) = process.root_definitions();
        before
            .iter()
            .chain(after)
            .map(flow_domain::DefinitionValue::project)
    });
    changed_pairs(
        request,
        definitions,
        ReviewRejection::DuplicateDefinitionId,
        |id, old, new| result.push(FlowReview::Definition { id, old, new }),
    )?;
    let links = [old, new].map(|p| p.data_links().iter().map(|d| Some((&d.id, d))));
    changed_pairs(
        request,
        links,
        ReviewRejection::DuplicateDataLinkId,
        |id, old, new| result.push(FlowReview::DataLink { id, old, new }),
    )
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
        | FlowReview::Names(_)
        | FlowReview::Execution { .. }
        | FlowReview::TaskIo { .. }
        | FlowReview::Property { .. }
        | FlowReview::DataLink { .. }
        | FlowReview::Data { .. }
        | FlowReview::Definition { .. }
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

/// 各側の ID を一度だけ登録し、宣言順に依存せず相違だけを渡す。
pub(crate) fn changed_pairs<'a, T: Copy + PartialEq>(
    request: &crate::ReviewRequest,
    sides: [impl Iterator<Item = Option<(&'a ElementId, T)>>; 2],
    duplicate: ReviewRejection,
    mut emit: impl FnMut(&'a ElementId, Option<T>, Option<T>),
) -> Result<(), ReviewRejection> {
    let mut index = BTreeMap::new();
    for (side, items) in sides.into_iter().enumerate() {
        for item in items {
            check_request(request)?;
            if let Some((id, value)) = item
                && index.entry(id).or_insert([None, None])[side]
                    .replace(value)
                    .is_some()
            {
                return Err(duplicate);
            }
        }
    }
    for (id, [old, new]) in index {
        check_request(request)?;
        if old != new {
            emit(id, old, new);
        }
    }
    Ok(())
}

pub(crate) fn check_request(request: &crate::ReviewRequest) -> Result<(), ReviewRejection> {
    if request.is_cancelled() {
        return Err(ReviewRejection::Cancelled);
    }
    Ok(())
}
