use super::{DragPreview, Drawing, Edit, Editor, ElementId, NodeKind};
use crate::{Sheet, projection::caption};
use alloc::boxed::Box;
use flow_domain::{FlowNode, Process};

type TestResult<T = ()> = Result<T, &'static str>;

fn id(s: &str) -> TestResult<ElementId> {
    ElementId::parse(s).map_err(|_| "id")
}

fn data_editor() -> TestResult<Editor> {
    let process = Process::new(Some(id("p")?), None, alloc::vec![]);
    let sheet = Sheet::new(process.clone(), false, false);
    let process = core::cell::RefCell::new(process);
    Ok(Editor::new(
        sheet,
        Box::new(move |_, request| {
            let mut p = process.borrow_mut();
            *p = if let Drawing::Edit(Edit::PlaceData(data)) = request {
                p.placed_data((id("object")?, id("ref")?), data)
            } else if let Drawing::Edit(Edit::PlaceStore { name, x, y }) = request {
                p.placed_store(id("store")?, name, (x, y))
            } else if let Drawing::Edit(Edit::Move { id, x, y }) = request {
                p.moved(id, x, y)
            } else if let Drawing::Edit(Edit::SetDataState { id, name }) = request {
                p.with_data_state(id, name)
            } else if let Drawing::Edit(Edit::SetCollection { id, collection }) = request {
                p.with_collection(id, collection)
            } else if let Drawing::Edit(Edit::CreateStore { id: key, name }) = request {
                p.with_new_store(key, id("target")?, name)
            } else if let Drawing::Edit(Edit::AssignStore { id, store }) = request {
                p.with_store_target(id, store)
            } else if let Drawing::Edit(Edit::RenameStore { id, name }) = request {
                p.renamed_store(id, name)
            } else if let Drawing::Edit(Edit::RemoveStore(id)) = request {
                p.removed_store(id)
            } else if let Drawing::Edit(Edit::Remove(id)) = request {
                p.removed(id)
            } else {
                return Err("unexpected edit");
            }
            .map_err(|_| "data")?;
            Ok(Sheet::new(p.clone(), true, false))
        }),
    ))
}

#[test]
fn store_management_without_shapes() -> TestResult {
    use crate::tool::Tool;
    let size = (680, 420);
    let mut e = data_editor()?;
    assert!(!e.visible(Tool::ManageStores) && !e.available(Tool::ManageStores));
    e.activate(Tool::DataStore, size, None);
    e.click(Some("表示名"));
    e.activate(Tool::NewStore, size, Some("旧名"));
    let target = id("target")?;
    e.edit_store(&target, Some("変更"));
    assert_eq!(e.name(), "表示名");
    assert_eq!(e.store_target(), Some("target"));
    e.apply(Drawing::Edit(Edit::Remove(&id("store")?)));
    assert!(
        e.selected.is_none() && e.visible(Tool::ManageStores) && e.available(Tool::ManageStores)
    );
    let p = crate::store_picker::StorePicker::management(&e).ok_or("manager")?;
    let item = p.chosen_store().ok_or("item")?;
    assert_eq!(item.id, target);
    assert_eq!(item.name.as_deref(), Some("変更"));
    assert_eq!(item.count, 0);
    e.edit_store(&target, None);
    assert!(!e.visible(Tool::ManageStores) && !e.available(Tool::ManageStores));
    Ok(())
}

#[test]
fn store_assignment_uses_selected_candidate_only_after_accept() -> TestResult {
    use crate::{action::Action, modal::Modal, tool::Tool};
    let size = (700, 590);
    let mut e = data_editor()?;
    e.activate(Tool::DataStore, size, None);
    e.click(Some("記録"));
    assert!(!e.available(Tool::StoreTarget) && e.available(Tool::NewStore));
    e.activate(Tool::NewStore, size, Some("　"));
    assert_eq!(e.notice, e.text().invalid);
    e.activate(Tool::NewStore, size, Some("新規"));
    assert_eq!(e.store_target(), Some("target"));
    let mut picker = Modal::store_list(&e, Action::Field).ok_or("picker")?;
    assert_eq!(picker.value(), Some("target"));
    picker
        .stores
        .as_mut()
        .ok_or("list")?
        .cursor
        .select(Action::ListRow(0));
    assert_eq!(picker.value(), Some(""));
    e.activate(Tool::StoreTarget, size, None);
    assert_eq!(e.store_target(), Some("target"));
    e.activate(Tool::StoreTarget, size, picker.value());
    assert_eq!(e.store_target(), Some(e.text().unset));
    assert!(e.available(Tool::StoreTarget));
    assert_eq!(e.name(), "記録");
    Ok(())
}

#[test]
fn store_reference_tool_selects_store_and_omits_collection() -> TestResult {
    use crate::tool::Tool;
    let size = (700, 590);
    let mut e = data_editor()?;
    e.activate(Tool::DataStore, size, None);
    e.motion((290, 230));
    assert_eq!(
        e.prompt(Tool::Canvas),
        Some((e.text().name_label, e.text().data_store.into()))
    );
    e.click(None);
    assert!(e.sheet.process.data().is_empty());
    e.click(Some("仕入台帳"));
    assert_eq!(e.selected_kind(), e.text().data_store);
    assert_eq!(e.store_target(), Some(e.text().unset));
    assert_eq!(e.hit((290, 230)), Some(id("store")?));
    assert!(e.available(Tool::Name) && e.available(Tool::DataState));
    assert!(!e.visible(Tool::Collection) && !e.available(Tool::Collection));
    check_store_move_and_cycle(e, size)
}

fn check_store_move_and_cycle(mut e: Editor, size: (i32, i32)) -> TestResult {
    use crate::tool::Tool;
    e.activate(Tool::DataState, size, Some("更新済"));
    e.press((290, 230));
    assert!(!e.release((350, 270)));
    assert_eq!(e.hit((350, 270)), Some(id("store")?));
    assert_eq!(e.state_name(), "更新済");
    e.activate(Tool::DataObject, size, None);
    e.motion((200, 200));
    e.click(Some("納品書"));
    assert!(e.visible(Tool::Collection));
    e.activate(Tool::Previous, size, None);
    assert_eq!(e.name(), "仕入台帳");
    e.activate(Tool::Connect, size, None);
    assert!(e.hit((350, 270)).is_none() && !e.available(Tool::Next));
    Ok(())
}

#[test]
fn data_properties_current_values_and_cancel() -> TestResult {
    use crate::tool::Tool;
    let size = (960, 640);
    let mut e = data_editor()?;
    assert!(!e.visible(Tool::DataState) && !e.available(Tool::Collection));
    e.activate(Tool::DataObject, size, None);
    e.click(Some("控え"));
    assert!(e.available(Tool::DataState) && e.available(Tool::Collection));
    assert_eq!(e.collection_label(), e.text().single);
    e.activate(Tool::DataState, size, Some("確認中"));
    assert_eq!(
        e.prompt(Tool::DataState),
        Some((e.text().data_state, "確認中".into()))
    );
    e.activate(Tool::DataState, size, None);
    e.activate(Tool::Collection, size, None);
    assert!(e.label(Tool::DataState).contains("確認中"));
    assert_eq!(e.collection_label(), e.text().collection);
    e.activate(Tool::DataState, size, Some(""));
    assert_eq!(e.state_name(), "");
    e.sheet.process = e.sheet.process.into_review_only();
    for tool in [Tool::DataState, Tool::Collection] {
        assert!(e.visible(tool) && !e.available(tool));
    }
    Ok(())
}

#[test]
fn data_properties_shared_definition_exposes_count_and_locks_collection() -> TestResult {
    use crate::tool::Tool;
    let size = (700, 590);
    let mut e = data_editor()?;
    e.activate(Tool::DataObject, size, None);
    e.click(Some("控え"));
    let mut items = e.sheet.process.data().to_vec();
    let mut other = items[1].clone();
    if let flow_domain::DataItem::Reference {
        id: key, bounds, ..
    } = &mut other
    {
        *key = id("second")?;
        *bounds = flow_domain::Bounds::new(345., 155., 36., 50.).map_err(|_| "bounds")?;
    }
    items.push(other);
    e.sheet.process = e.sheet.process.with_data(items);
    assert!(e.visible(Tool::Collection) && !e.available(Tool::Collection));
    assert!(e.label(Tool::Collection).contains("× 2"));
    assert!(e.available(Tool::DataState));
    Ok(())
}

#[test]
fn data_properties_hits_skip_invisible_fields() -> TestResult {
    use crate::{action::Action, controls::Controls, tool::Tool};
    let mut s = Controls::initial();
    let mut e = data_editor()?;
    e.activate(Tool::DataObject, (960, 640), None);
    e.click(Some("控え"));
    s.editor = Some(e);
    for (w, h) in [(680, 420), (700, 590), (1280, 800)] {
        s.width = w;
        s.height = h;
        for tool in [Tool::DataState, Tool::Collection] {
            let [x, y, width, height] = tool.bounds(w, h);
            for (i, j) in [(x, y), (x + width - 1, y + height - 1)] {
                assert!(s.press(i, j));
                assert!(s.release(i, j) == Some(Action::Draw(tool)));
            }
        }
    }
    Ok(())
}

#[test]
fn data_tool_places_selects_and_moves_without_becoming_an_endpoint() -> TestResult {
    use crate::tool::Tool;
    let size = (960, 640);
    let mut e = data_editor()?;
    e.activate(Tool::DataObject, size, None);
    e.motion((340, 220));
    assert!(e.prompt(Tool::Canvas).is_some());
    e.click(None);
    assert!(e.sheet.process.data().is_empty());
    e.click(Some("申請"));
    assert_eq!(e.name(), "申請");
    assert_eq!(e.selected_kind(), e.text().data_object);
    assert_eq!(e.hit((340, 220)), Some(id("ref")?));
    e.press((340, 220));
    assert!(!e.release((420, 300)));
    assert_eq!(e.hit((420, 300)), Some(id("ref")?));
    assert_eq!(e.hit((340, 220)), None);
    check_data_cycle(e, size)
}

fn check_data_cycle(mut e: Editor, size: (i32, i32)) -> TestResult {
    use crate::tool::Tool;
    assert_eq!(e.shape_count(), 1);
    assert!(e.description().contains("要素 1"));
    e.selected = None;
    assert!(e.available(Tool::Next) && e.available(Tool::Previous));
    e.activate(Tool::Next, size, None);
    assert_eq!(e.selected, Some(id("ref")?));
    assert!(e.connection_handles().is_none());
    assert!(e.available(Tool::Name) && e.available(Tool::Delete));
    e.activate(Tool::Connect, size, None);
    assert!(!e.available(Tool::Next));
    assert_eq!(e.hit((420, 300)), None);
    e.click(None);
    assert!(e.source.is_none());
    Ok(())
}

#[test]
fn boundary_order_follows_visibility_and_hit_priority() -> TestResult {
    use flow_domain::{Attachment, BoundaryEvent, Bounds};
    let mut e = editor()?;
    let host = FlowNode::new(id("a")?, NodeKind::Task, None)
        .with_bounds(Bounds::new(10., 10., 164., 90.).map_err(|_| "bounds")?);
    let event = FlowNode::new(
        id("alarm")?,
        NodeKind::Boundary(BoundaryEvent::Escalation),
        None,
    )
    .with_attachment(Some(Attachment {
        activity: id("a")?,
        cancel: Some(true),
        parallel: None,
    }))
    .with_bounds(Bounds::new(70., 82., 36., 36.).map_err(|_| "bounds")?);
    for nodes in [
        alloc::vec![event.clone(), host.clone()],
        alloc::vec![host.clone(), event.clone()],
    ] {
        e.sheet.process = Process::new(None, None, alloc::vec![]).with_nodes(nodes.clone());
        for zoom in [40, 100, 150] {
            e.view.zoom = zoom;
            let at = |x, y| {
                let (i, j) = e.view.screen(x, y);
                e.hit((i as i32, j as i32))
            };
            assert_eq!(at(88., 91.), Some(id("alarm")?));
            assert_eq!(at(88., 109.), Some(id("alarm")?));
            assert_eq!(at(55., 85.), Some(id("a")?));
        }
        assert!(e.sheet.process.nodes() == nodes);
    }
    let parent = FlowNode::new(id("outer")?, NodeKind::SubProcess, None);
    for folded in [false, true] {
        let p = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![
            parent.clone().with_collapsed(folded),
            event.clone().with_parent(Some(id("outer")?)),
            host.clone().with_parent(Some(id("outer")?)),
        ]);
        assert_eq!(
            crate::projection::paint_order(&p).count(),
            if folded { 1 } else { 3 }
        );
    }
    Ok(())
}

#[test]
fn internal_pool_name_fits_and_is_selectable() -> TestResult {
    let mut e = editor()?;
    let area = flow_domain::Bounds::new(10., 10., 680., 200.).map_err(|_| "bounds")?;
    let mut pool =
        FlowNode::new(id("Pool")?, NodeKind::Pool, Some("受付".into())).with_bounds(area);
    let mut external = pool.clone();
    external.set_process_scope(None);
    assert_eq!(
        crate::tool::node_kind_label(&external, e.text()),
        e.text().pool
    );
    pool.set_process_scope(Some(alloc::sync::Arc::new(id("Proc")?)));
    e.sheet.process = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![pool]);
    for size in [(680, 420), (1024, 700), (1440, 900)] {
        e.view.fit(&e.sheet.process, size);
        let (x, y) = e.view.screen(10., 110.);
        let (l, t) = crate::projection::pool_heading(x, y);
        assert!(l >= super::Tool::Canvas.bounds(size.0, size.1)[0] as f32);
        e.selected = e.hit(((l + 35.) as i32, (t + 9.) as i32));
        assert_eq!(e.selected_kind(), e.text().internal_pool);
        assert!(e.description().contains(e.text().internal_pool));
        assert!(e.node_at(((x + 24.) as i32, y as i32)).is_none());
    }
    Ok(())
}

#[test]
fn collaboration_review_pool_border_does_not_capture_interior() -> TestResult {
    let mut e = editor()?;
    let area = flow_domain::Bounds::new(10., 10., 360., 200.).map_err(|_| "bounds")?;
    let mut pool = FlowNode::new(id("Pool")?, NodeKind::Pool, None).with_bounds(area);
    pool.set_process_scope(Some(alloc::sync::Arc::new(id("Owner")?)));
    e.sheet.process = Process::new(None, None, alloc::vec![])
        .with_nodes(alloc::vec![pool])
        .into_review_only();
    let point = |x| {
        let (px, py) = e.view.screen(x, 100.);
        (px as i32, py as i32)
    };
    assert_eq!(e.node_at(point(12.)).map(FlowNode::id), Some(&id("Pool")?));
    assert!(e.node_at(point(120.)).is_none());
    Ok(())
}

#[test]
fn vertical_pool_disables_only_horizontal_lane_creation() -> TestResult {
    use crate::tool::Tool;
    let mut e = editor()?;
    for horizontal in [Some(false), Some(true), None] {
        let pool = flow_domain::Participant {
            id: id("desk")?,
            horizontal,
            collaboration: id("c")?,
            name: None,
            bounds: flow_domain::Bounds::new(0., 0., 460., 160.).map_err(|_| "bounds")?,
            before_process: true,
            label: None,
        };
        e.sheet.process = e.sheet.process.clone().with_participant(Some(pool));
        assert_eq!(e.available(Tool::AddLane), horizontal != Some(false));
        assert!(e.available(Tool::Place(NodeKind::Task)));
    }
    Ok(())
}

#[test]
fn subprocess_heading_limits_follow_zoom_and_child_scope() -> TestResult {
    use crate::projection::HeadingLimits;
    let mut e = editor()?;
    let outer = FlowNode::new(id("outer")?, NodeKind::SubProcess, None)
        .with_bounds(flow_domain::Bounds::new(0., 0., 400., 240.).map_err(|_| "bounds")?);
    let inner = FlowNode::new(id("inner")?, NodeKind::SubProcess, None)
        .with_parent(Some(outer.id().clone()))
        .with_bounds(flow_domain::Bounds::new(50., 36., 260., 160.).map_err(|_| "bounds")?);
    let task = e.sheet.process.nodes()[0]
        .clone()
        .with_parent(Some(inner.id().clone()))
        .with_bounds(flow_domain::Bounds::new(70., 72., 138., 76.).map_err(|_| "bounds")?);
    e.sheet.process = Process::new(None, None, alloc::vec![])
        .with_nodes(alloc::vec![outer.clone(), inner.clone(), task])
        .into_review_only();
    let limits = HeadingLimits::new(&e.sheet.process);
    assert_eq!(limits.height(&outer, 1.), 27.);
    assert_eq!(limits.height(&inner, 0.5), 18.);
    assert_eq!(limits.height(&inner.with_collapsed(true), 0.5), 27.);
    Ok(())
}

#[test]
fn subprocess_heading_does_not_mask_call_target_declared_first() -> TestResult {
    let mut e = editor()?;
    let target = id("target")?;
    let mut outer = FlowNode::new(
        id("outer")?,
        NodeKind::CallActivity(flow_domain::CallKind::Process),
        None,
    )
    .with_bounds(flow_domain::Bounds::new(0., 0., 400., 240.).map_err(|_| "bounds")?);
    outer.set_call(flow_domain::CallKind::Process, target.clone());
    let mut task = e.sheet.process.nodes()[0]
        .clone()
        .with_bounds(flow_domain::Bounds::new(70., 36., 138., 76.).map_err(|_| "bounds")?);
    task.set_process_scope(Some(alloc::sync::Arc::new(target)));
    e.sheet.process = Process::new(None, None, alloc::vec![])
        .with_nodes(alloc::vec![task, outer])
        .into_review_only();
    e.view.zoom = 50;
    let select = |y| {
        let (x, y) = e.view.screen(120., y);
        e.node_at((x as i32, y as i32)).map(FlowNode::id)
    };
    assert_eq!(select(10.), Some(&id("outer")?));
    assert_eq!(select(40.), Some(&id("a")?));
    Ok(())
}

#[test]
fn vertical_lane_header_hit_stops_before_first_node() -> TestResult {
    use flow_domain::{Bounds, Lane};
    let mut e = editor()?;
    let lane = Lane::new(
        id("col")?,
        "受付",
        Bounds::new(10., 10., 180., 270.).map_err(|_| "bounds")?,
    )
    .map_err(|_| "lane")?
    .with_layout(Some(false), None);
    let task = FlowNode::new(id("task")?, NodeKind::Task, None)
        .with_bounds(Bounds::new(20., 34., 100., 50.).map_err(|_| "task")?);
    e.sheet.process = Process::new(None, None, alloc::vec![])
        .with_nodes(alloc::vec![task])
        .with_lanes(alloc::vec![lane])
        .map_err(|_| "lanes")?
        .into_review_only();
    for zoom in [51, 115, 150] {
        e.view.zoom = zoom;
        let hit = |x, y| {
            let (i, j) = e.view.screen(x, y);
            e.hit((i as i32, j as i32))
        };
        assert_eq!(hit(150., 18.), Some(id("col")?));
        assert_eq!(hit(150., 38.), None);
        assert_eq!(hit(72., 52.), Some(id("task")?));
    }
    Ok(())
}

#[test]
fn lane_heading_clears_first_task_and_shares_hit_area() -> TestResult {
    use flow_domain::{Bounds, Lane};
    let mut e = editor()?;
    let lane = |name, y| -> TestResult<Lane> {
        Lane::new(
            id(name)?,
            name,
            Bounds::new(-45., y, 540., 175.).map_err(|_| "bounds")?,
        )
        .map_err(|_| "lane")
    };
    e.sheet.process = e
        .sheet
        .process
        .clone()
        .with_lanes(alloc::vec![lane("upper", 0.)?, lane("lower", 175.)?])
        .map_err(|_| "lanes")?;
    let original = e.sheet.process.clone();
    let headers: alloc::vec::Vec<_> = crate::projection::lane_headers(&original)
        .map(|(_, w, _)| w)
        .collect();
    assert_eq!(headers, [37., 37.]);
    for zoom in [34, 93, 150] {
        e.view.zoom = zoom;
        let at = |x, y| {
            let (i, j) = e.view.screen(x, y);
            e.hit((i as i32, j as i32))
        };
        assert_eq!(at(-27., 36.), Some(id("upper")?));
        assert_eq!(at(-27., 215.), Some(id("lower")?));
        assert_eq!(at(24., 36.), Some(id("a")?));
        assert_eq!(at(24., 315.), None);
    }
    assert_eq!(e.sheet.process, original);
    Ok(())
}

#[test]
fn child_lane_hit_and_permissions_keep_the_parent_frame_fixed() -> TestResult {
    use crate::tool::Tool;
    use flow_domain::{Bounds, Lane, LaneParent};
    let mut e = editor()?;
    let lane = |key, x, w| -> TestResult<Lane> {
        let b = Bounds::new(x, 0., w, 400.).map_err(|_| "bounds")?;
        Lane::new(id(key)?, key, b).map_err(|_| "lane")
    };
    let outer = LaneParent {
        lane: lane("parent", -70., 570.)?,
        child_set: None,
        child_name: None,
    };
    e.sheet.process = e
        .sheet
        .process
        .clone()
        .with_lanes(alloc::vec![lane("child", -40., 540.)?])
        .and_then(|doc| doc.with_lane_parent(outer))
        .map_err(|_| "nest")?;
    let hit = |x| {
        let (x, y) = e.view.screen(x, 120.);
        e.hit((x as i32, y as i32))
    };
    assert_eq!(hit(-60.), None);
    assert_eq!(hit(-20.), Some(id("child")?));
    e.selected = Some(id("child")?);
    assert!(e.available(Tool::Name));
    assert!(!e.available(Tool::Delete));
    assert!(!e.available(Tool::AddLane));
    Ok(())
}

#[test]
fn nested_process_allows_renaming_without_structure_tools() -> TestResult {
    use crate::tool::Tool;
    let mut e = editor()?;
    let outer = FlowNode::new(id("outer")?, NodeKind::SubProcess, None);
    let inner =
        FlowNode::new(id("inner")?, NodeKind::SubProcess, None).with_parent(Some(id("outer")?));
    e.sheet.process = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![outer, inner]);
    e.selected = Some(id("inner")?);
    assert!(e.available(Tool::Name));
    for tool in [
        Tool::Place(NodeKind::Task),
        Tool::Connect,
        Tool::Delete,
        Tool::ToggleSub,
        Tool::AddLane,
        Tool::Straighten,
    ] {
        assert!(!e.available(tool));
    }
    Ok(())
}

#[test]
fn subplane_does_not_offer_inline_expansion() -> TestResult {
    let mut e = editor()?;
    let sub = id("sub")?;
    let node = FlowNode::new(sub.clone(), NodeKind::SubProcess, None)
        .with_bounds(
            NodeKind::SubProcess
                .initial_bounds(0., 0.)
                .map_err(|_| "bounds")?,
        )
        .with_collapsed(true);
    e.sheet.process = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![node]);
    e.selected = Some(sub.clone());
    assert!(e.available(crate::tool::Tool::ToggleSub));
    e.sheet.process = e.sheet.process.clone().with_subplane(Some(sub));
    assert!(!e.available(crate::tool::Tool::ToggleSub));
    Ok(())
}

#[test]
fn subprocess_hit_prefers_children_and_skips_hidden_links() -> TestResult {
    let mut e = editor()?;
    let sub = id("sub")?;
    let node = |s, kind: NodeKind, x, y| -> TestResult<FlowNode> {
        Ok(FlowNode::new(id(s)?, kind, None)
            .with_bounds(kind.initial_bounds(x, y).map_err(|_| "bounds")?))
    };
    let nested = |s, x| node(s, NodeKind::Task, x, 72.).map(|n| n.with_parent(Some(sub.clone())));
    let p = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![
        node("sub", NodeKind::SubProcess, 0., 0.)?,
        nested("a", 60.)?,
        nested("b", 320.)?
    ]);
    e.sheet.process = p
        .with_connection(id("link")?, &id("a")?, &id("b")?)
        .map_err(|_| "link")?;
    let (x, y) = e.view.screen(255., 110.);
    let middle = (x as i32, y as i32);
    assert_eq!(e.hit(middle), Some(id("link")?));
    e.sheet.process = e.sheet.process.toggled(&sub).map_err(|_| "toggle")?;
    assert_eq!(e.hit(middle), Some(sub));
    Ok(())
}

fn editor() -> TestResult<Editor> {
    let task = |name: &str, x, y| -> TestResult<_> {
        let area = NodeKind::Task.initial_bounds(x, y).map_err(|_| "bounds")?;
        Ok(FlowNode::new(id(name)?, NodeKind::Task, None).with_bounds(area))
    };
    let p = Process::new(None, None, alloc::vec![])
        .with_nodes(alloc::vec![task("a", 0., 0.)?, task("b", 300., 180.)?])
        .with_connection(id("ab")?, &id("a")?, &id("b")?)
        .map_err(|_| "connect")?
        .renamed(&id("ab")?, Some("承認"))
        .map_err(|_| "name")?;
    let sheet = Sheet::new(p.clone(), false, false);
    let process = core::cell::RefCell::new(p);
    Ok(Editor::new(
        sheet,
        Box::new(move |_, request| {
            let mut p = process.borrow_mut();
            *p = if let Drawing::Edit(Edit::Move { id, x, y }) = request {
                p.moved(id, x, y)
            } else if let Drawing::Edit(Edit::SetBends { id, bends }) = request {
                p.with_bends(id, bends)
            } else {
                return Err("unexpected request");
            }
            .map_err(|_| "edit")?;
            Ok(Sheet::new(p.clone(), true, false))
        }),
    ))
}

#[test]
fn threshold_is_in_screen_units_and_keys_remain_precise() -> TestResult {
    for zoom in [-50, 0, 50] {
        let mut e = editor()?;
        e.view.zoom_at(zoom, (144, 88));
        let scale = e.view.scale();
        let start = (144 + (60. * scale) as i32, 88 + (40. * scale) as i32);
        e.press(start);
        let y = start.1 + (180. * scale) as i32;
        e.motion((start.0 + 45, y - 7));
        let Some(DragPreview::Shape(_, g)) = e.drag.as_ref().and_then(|d| d.preview.as_ref())
        else {
            return Err("preview");
        };
        assert!(g.horizontal.is_none());
        e.motion((start.0 + 45, y - 6));
        let Some(DragPreview::Shape(b, g)) = e.drag.as_ref().and_then(|d| d.preview.as_ref())
        else {
            return Err("preview");
        };
        assert_eq!(g.horizontal, Some((369., 218.)));
        assert_eq!(b.origin().y(), 180.);
        assert!(!e.release((start.0 + 45, y - 6)));
        assert_eq!(
            e.node()
                .and_then(|n| n.bounds())
                .ok_or("bounds")?
                .origin()
                .y(),
            180.
        );
        e.nudge((0, 1));
        assert_eq!(
            e.node()
                .and_then(|n| n.bounds())
                .ok_or("bounds")?
                .origin()
                .y(),
            180. + 1. / scale
        );
    }
    Ok(())
}

#[test]
fn shift_and_cancel_do_not_leave_a_snap() -> TestResult {
    let mut e = editor()?;
    e.press((213, 126));
    e.motion((303, 302));
    e.cancel();
    assert!(!e.release((303, 302)));
    assert_eq!(
        e.sheet.process.nodes()[0]
            .bounds()
            .ok_or("node")?
            .origin()
            .y(),
        0.
    );
    e.press((213, 126));
    e.free_move = true;
    assert!(!e.release((303, 302)));
    assert_eq!(
        e.node()
            .and_then(|n| n.bounds())
            .ok_or("bounds")?
            .origin()
            .y(),
        176.
    );
    Ok(())
}

#[test]
fn inserted_bend_and_caption_share_the_committed_ports() -> TestResult {
    let mut e = editor()?;
    let ab = id("ab")?;
    e.press((363, 216));
    e.motion((510, 130));
    let preview = e.route_preview(&ab).ok_or("preview")?.clone();
    let bend = &preview.points()[1];
    assert_eq!((bend.x(), bend.y()), (369., 38.));
    let flow = &e.sheet.process.flows()[0];
    let (_, x, y) = caption(flow, Some(&preview), e.text()).ok_or("label")?;
    assert_ne!(caption(flow, None, e.text()), Some(("承認", x, y)));
    assert!(!e.release((510, 130)));
    let flow = &e.sheet.process.flows()[0];
    assert_eq!(flow.layout(), Some(&preview));
    assert_eq!(caption(flow, None, e.text()), Some(("承認", x, y)));
    e.press((513, 126));
    e.motion((509, 154));
    let points = e.route_preview(&ab).ok_or("moved bend")?.points();
    assert_eq!(points.len(), 3);
    assert_eq!(points[1].x(), 369.);
    e.free_move = true;
    assert!(!e.release((509, 154)));
    assert_eq!(
        e.sheet.process.flows()[0]
            .layout()
            .ok_or("layout")?
            .points()[1]
            .x(),
        365.
    );
    Ok(())
}

#[test]
fn a_different_size_can_align_by_center_or_by_edge() -> TestResult {
    let mut e = editor()?;
    let p = &e.sheet.process;
    let bounds = NodeKind::End
        .initial_bounds(300., 180.)
        .map_err(|_| "bounds")?;
    let other = FlowNode::new(id("b")?, NodeKind::End, None).with_bounds(bounds);
    e.sheet.process = p
        .clone()
        .with_nodes(alloc::vec![p.nodes()[0].clone(), other]);
    for (delta, expected) in [
        ((246, 156), (249., 160.)),
        ((295, 182), (300., 180.)),
        ((200, 144), (198., 140.)),
    ] {
        e.press((213, 126));
        e.motion((213 + delta.0, 126 + delta.1));
        let Some(DragPreview::Shape(b, g)) = e.drag.as_ref().and_then(|d| d.preview.as_ref())
        else {
            return Err("preview");
        };
        assert_eq!((b.origin().x(), b.origin().y()), expected);
        assert!(g.vertical.is_some() && g.horizontal.is_some());
        e.cancel();
    }
    Ok(())
}

#[test]
fn grid_keeps_the_other_axis_aligned_and_does_not_edit_on_toggle() -> TestResult {
    let mut e = editor()?;
    let original = e.sheet.process.clone();
    assert!(!e.view.grid.enabled());
    let size = (960, 540);
    toggle(&mut e, size)?;
    assert!(e.view.grid.enabled() && !e.sheet.dirty);
    e.press((213, 126));
    e.motion((303, 302));
    let Some(DragPreview::Shape(b, g)) = e.drag.as_ref().and_then(|d| d.preview.as_ref()) else {
        return Err("preview");
    };
    // 中心 x=159 は格子の168へ。y は格子の216より他工程の中心218を優先。
    assert_eq!((b.origin().x(), b.origin().y()), (99., 180.));
    assert!(g.vertical.is_none() && g.horizontal.is_some());
    toggle(&mut e, size)?;
    let Some(DragPreview::Shape(b, _)) = e.drag.as_ref().and_then(|d| d.preview.as_ref()) else {
        return Err("free x");
    };
    assert_eq!(b.origin().x(), 90.);
    e.cancel();
    assert!(!e.release((303, 302)));
    assert_eq!(e.sheet.process, original);
    toggle(&mut e, size)?;
    e.press((213, 126));
    e.free_move = true;
    assert!(!e.release((303, 302)));
    let b = e.node().and_then(|n| n.bounds()).ok_or("bounds")?;
    assert_eq!((b.origin().x(), b.origin().y()), (90., 176.));
    Ok(())
}
#[test]
fn grid_bends_preserve_ports_and_do_not_collapse_segments() -> TestResult {
    let mut e = editor()?;
    let ab = id("ab")?;
    e.view.grid = crate::Grid::INITIAL.toggled();
    e.press((363, 216));
    e.motion((481, 130));
    let layout = e.route_preview(&ab).ok_or("preview")?.clone();
    let bend = &layout.points()[1];
    assert_eq!((bend.x(), bend.y()), (336., 38.));
    assert!(!e.release((481, 130)));
    assert_eq!(e.sheet.process.flows()[0].layout(), Some(&layout));
    let p = flow_domain::Waypoint::new(48., 72.).map_err(|_| "point")?;
    assert_eq!(e.aligned_bend((56., 79.), &p, bend).0, (56., 79.));
    Ok(())
}
#[test]
fn typed_tasks_prompt_in_the_active_language_and_hit_like_tasks() -> TestResult {
    use crate::{Language, tool::Tool};
    let mut e = editor()?;
    for lang in Language::ALL {
        e.set_language(lang);
        let t = lang.text();
        for (kind, label) in [
            (NodeKind::UserTask, t.user_task),
            (NodeKind::ServiceTask, t.service_task),
            (NodeKind::ManualTask, t.manual_task),
            (NodeKind::BusinessRuleTask, t.business_rule_task),
            (NodeKind::ScriptTask, t.script_task),
        ] {
            e.tool = Tool::Place(kind);
            assert_eq!(e.label(e.tool), label);
            assert_eq!(e.prompt(Tool::Canvas), Some((t.task_name, label.into())));
            let b = kind.initial_bounds(0., 0.).map_err(|_| "bounds")?;
            let node = FlowNode::placed(id("typed")?, kind, Some("確認"), b).map_err(|_| "name")?;
            e.sheet.process = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![node]);
            assert_eq!(e.hit((148, 92)), Some(id("typed")?));
            assert_eq!(e.hit((286, 92)), None);
            e.tool = Tool::Select;
            e.selected = Some(id("typed")?);
            assert!(e.description().contains(label));
        }
    }
    Ok(())
}

#[test]
fn new_placement_uses_the_same_center_as_the_crosshair() -> TestResult {
    let mut e = editor()?;
    e.view.grid = crate::Grid::INITIAL.toggled();
    assert!(
        e.activate(super::Tool::Place(NodeKind::Task), (960, 540), None)
            .is_none()
    );
    e.motion((442, 261));
    assert_eq!(e.placement_center(), (288., 168.));
    e.free_move = true;
    assert_eq!(e.placement_center(), (298., 173.));
    e.free_move = false;
    e.view.zoom_at(80, e.cursor);
    assert_eq!(e.placement_center(), (288., 168.));
    e.cancel();
    assert!(!e.sheet.dirty);
    Ok(())
}

fn toggle(e: &mut Editor, size: (i32, i32)) -> TestResult {
    let Some(crate::Intent::SaveGrid(grid)) = e.activate(super::Tool::Grid, size, None) else {
        return Err("grid intent");
    };
    e.present_grid(Ok(grid));
    Ok(())
}

#[test]
fn grid_spacing_waits_for_success_and_does_not_enter_history() -> TestResult {
    let mut e = editor()?;
    let size = (960, 540);
    let original = e.sheet.process.clone();
    let spacing = super::Tool::Spacing;
    assert!(e.activate(spacing, size, Some("11")).is_none());
    assert!(!e.notice.is_empty());
    let Some(crate::Intent::SaveGrid(next)) = e.activate(spacing, size, Some("36")) else {
        return Err("spacing intent");
    };
    assert_eq!(next.spacing(), 36);
    assert!(!next.enabled());
    assert_eq!(e.view.grid, crate::Grid::INITIAL);
    e.present_grid(Err("write failed"));
    assert_eq!(e.notice, "write failed");
    assert_eq!(e.view.grid, crate::Grid::INITIAL);
    let Some(crate::Intent::SaveGrid(retry)) = e.activate(spacing, size, Some("36")) else {
        return Err("retry");
    };
    e.present_grid(Ok(retry));
    assert!(e.notice.is_empty());
    assert_eq!(e.view.grid, retry);
    assert_eq!(e.sheet.process, original);
    assert!(!e.sheet.dirty);
    Ok(())
}

#[test]
fn restored_grid_controls_placement_and_survives_reset() -> TestResult {
    let mut e = editor()?;
    let original = e.sheet.process.clone();
    e.present_grid(Ok(crate::Grid::new(false, 36).ok_or("spacing")?));
    toggle(&mut e, (960, 540))?;
    assert!(e.view.grid.enabled());
    e.motion((428, 290));
    assert_eq!(e.placement_center(), (288., 216.));
    e.view.zoom_at(-75, e.cursor);
    assert_eq!(e.view.grid_step(), 72.);
    e.view.reset();
    assert_eq!(e.view.grid_step(), 36.);
    assert!(e.view.grid.enabled());
    assert_eq!(e.sheet.process, original);
    assert!(!e.sheet.dirty);
    Ok(())
}

#[test]
fn nearby_rows_prefer_short_guides_and_do_not_flicker() -> TestResult {
    let mut e = editor()?;
    let task = |name: &str, x, y| -> TestResult<_> {
        let area = NodeKind::Task.initial_bounds(x, y).map_err(|_| "bounds")?;
        Ok(FlowNode::new(id(name)?, NodeKind::Task, None).with_bounds(area))
    };
    e.sheet.process = e.sheet.process.clone().with_nodes(alloc::vec![
        task("a", 0., 0.)?,
        task("far", 900., 180.)?,
        task("b", 300., 180.)?,
        task("c", 450., 185.)?
    ]);
    let guide = |e: &mut Editor, y| -> TestResult<_> {
        e.motion((313, 126 + y));
        let Some(DragPreview::Shape(_, g)) = e.drag.as_ref().and_then(|d| d.preview.as_ref())
        else {
            return Err("preview");
        };
        Ok(g.horizontal)
    };
    e.press((213, 126));
    let first = (369., 218.);
    let second = (519., 223.);
    for (y, expected) in [(180, first), (183, first), (184, second), (182, second)] {
        assert_eq!(guide(&mut e, y)?, Some(expected));
    }
    e.free_move = true;
    assert_eq!(guide(&mut e, 182)?, None);
    e.free_move = false;
    assert_eq!(guide(&mut e, 182)?, Some((369., 218.)));
    assert_eq!(guide(&mut e, 173)?, None);
    e.cancel();
    e.press((213, 126));
    assert_eq!(guide(&mut e, 183)?, Some((519., 223.)));
    assert!(!e.release((313, 182 + 126)));
    assert_eq!(
        e.node()
            .and_then(|n| n.bounds())
            .ok_or("node")?
            .origin()
            .y(),
        185.
    );
    Ok(())
}

#[test]
fn language_switch_preserves_drawing_and_selection() -> TestResult {
    use crate::{language::Language, tool::Tool};
    let mut e = editor()?;
    assert_eq!(e.language, Language::Ja);
    let before = e.sheet.process.clone();
    e.selected = Some(id("ab")?);
    e.view.zoom = 140;
    for lang in Language::ALL {
        e.set_language(lang);
        assert!(e.sheet.process == before && !e.sheet.dirty);
        assert_eq!(e.name(), "承認");
        assert_eq!(e.view.zoom, 140);
        assert!(e.tool == Tool::Select);
        assert_eq!(
            e.prompt(Tool::Name),
            Some((lang.text().rename, "承認".into()))
        );
        assert!(e.description().contains(lang.text().flows));
        assert_eq!(e.label(Tool::Place(NodeKind::Task)), lang.text().task);
    }
    Ok(())
}

#[test]
fn localized_delete_warning_keeps_the_name_and_flow_count() -> TestResult {
    use crate::{Language, tool::Tool};
    let mut e = editor()?;
    let selected = id("a")?;
    let name = "承認 📝".repeat(150);
    e.sheet.process = e
        .sheet
        .process
        .renamed(&selected, Some(&name))
        .map_err(|_| "name")?;
    e.selected = Some(selected);
    for lang in Language::ALL {
        e.set_language(lang);
        let warning = e.confirm(Tool::Delete).ok_or("warning")?;
        let (question, value) = warning.split_once('\n').ok_or("missing name")?;
        assert!(question.starts_with(lang.text().delete_node));
        assert!(question.ends_with(&alloc::format!("{} 1", lang.text().connected_flows)));
        assert_eq!(value, name);
    }
    Ok(())
}

#[test]
fn localized_feedback_for_import_requires_a_copy() -> TestResult {
    use crate::{ExternalNotice, FileStatus, Language, tool::Tool};
    let mut e = editor()?;
    e.sheet.external_notice = Some(ExternalNotice::SaveCopy);
    for lang in Language::ALL {
        e.set_language(lang);
        assert_eq!(e.hint(), lang.text().import_copy);
        assert_eq!(e.sheet.status_for(e.text()), lang.text().external);
        assert!(e.available(Tool::SaveAs));
        e.sheet.status = FileStatus::Opening;
        assert_eq!(e.sheet.status_for(e.text()), lang.text().opening);
        e.sheet.status = FileStatus::Saving;
        assert_eq!(e.sheet.status_for(e.text()), lang.text().saving);
        e.sheet.status = FileStatus::Idle;
    }
    Ok(())
}

#[test]
fn localized_feedback_follows_the_open_document_without_reloading() -> TestResult {
    use crate::{ExternalNotice, FileStatus, Language, tool::Tool};
    let mut e = editor()?;
    e.selected = Some(id("ab")?);
    e.sheet = e
        .sheet
        .with_file(Some("申請.bpmn".into()), false, FileStatus::Idle);
    e.sheet.process = e.sheet.process.clone().into_review_only();
    let before = e.sheet.process.clone();
    for reason in [
        ExternalNotice::Attribute,
        ExternalNotice::Structure,
        ExternalNotice::Extension,
        ExternalNotice::Diagram,
        ExternalNotice::Annotation,
        ExternalNotice::Version,
        ExternalNotice::EditRules,
    ] {
        e.sheet.external_notice = Some(reason);
        for lang in Language::ALL {
            e.set_language(lang);
            let t = lang.text();
            let description = e.description();
            assert!(e.hint().starts_with(t.read_only));
            assert!(description.contains(e.hint()) && description.contains("申請.bpmn"));
            assert_eq!(
                e.label(Tool::Name),
                alloc::format!("{}　承認", t.name_label)
            );
            assert_eq!(e.sheet.status_for(t), t.read_only);
            assert!(!e.available(Tool::Save) && !e.available(Tool::SaveAs));
            assert_eq!(e.sheet.process, before);
        }
    }
    Ok(())
}

#[test]
fn language_preference_errors_keep_current_view_and_allow_retry() -> TestResult {
    use crate::{
        Language, Presentation, action::Action, controls::Controls, modal::Modal, tool::Tool,
    };
    let mut s = Controls::initial();
    let mut e = editor()?;
    e.selected = Some(id("ab")?);
    e.view.grid = crate::Grid::new(true, 36).ok_or("grid")?;
    s.editor = Some(e);
    s.present(Presentation::Language(Err("unsupported")));
    assert_eq!(s.text().tag, "ja-JP");
    assert_eq!(s.editor.as_ref().ok_or("editor")?.notice, "unsupported");
    s.present(Presentation::Language(Ok(Language::De)));
    let previous = Action::Draw(Tool::Language);
    let choose = Action::Draw(Tool::Choose(Language::En));
    s.modal = Some(Modal::languages(previous));
    s.focus = choose;
    s.present(Presentation::Language(Err(Language::En.save_error())));
    assert_eq!(s.text().tag, "de-DE");
    assert!(s.focus == choose && s.enabled(choose));
    assert_eq!(
        s.modal.as_ref().ok_or("modal")?.feedback(s.text()),
        Language::En.save_error()
    );
    s.present(Presentation::Language(Ok(Language::En)));
    assert!(s.modal.is_none() && s.focus == previous);
    let e = s.editor.as_ref().ok_or("editor")?;
    assert_eq!(e.surface_name(), "NeNe Flow   |   Workflow");
    assert_eq!(e.name(), "承認");
    assert!(e.view.grid.enabled() && e.view.grid.spacing() == 36 && !e.sheet.dirty);
    Ok(())
}
