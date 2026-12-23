use super::{Drawing, Edit, Editor, ElementId, Gesture, NodeKind, Tool};
use crate::{alignment::Alignment, drag_preview::DragPreview};
use flow_domain::{Bounds, Waypoint};

fn pool_hit(p: (f32, f32), ((x, y), (r, b)): ((f32, f32), (f32, f32)), named: bool) -> bool {
    use crate::projection::{POOL_HEIGHT, POOL_WIDTH, pool_heading};
    if named && b - y >= POOL_HEIGHT as f32 {
        let (l, t) = pool_heading(x, (y + b) * 0.5);
        if (l..=l + POOL_WIDTH as f32).contains(&p.0) && (t..=t + POOL_HEIGHT as f32).contains(&p.1)
        {
            return true;
        }
    }
    (x..=r).contains(&p.0)
        && (y..=b).contains(&p.1)
        && (p.1 - y).min(b - p.1).min(p.0 - x).min(r - p.0) <= 6.
}

fn near(point: (f32, f32), a: (f32, f32), b: (f32, f32)) -> bool {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let t = (((point.0 - a.0) * dx + (point.1 - a.1) * dy) / (dx * dx + dy * dy).max(0.01))
        .clamp(0., 1.);
    let x = point.0 - a.0 - t * dx;
    let y = point.1 - a.1 - t * dy;
    x * x + y * y <= 25.
}

impl Editor {
    pub(super) fn node_at(&self, at: (i32, i32)) -> Option<&flow_domain::FlowNode> {
        let p = (at.0 as f32, at.1 as f32);
        let headings = crate::projection::HeadingLimits::new(&self.sheet.process);
        for n in crate::projection::paint_order(&self.sheet.process).rev() {
            let Some(bounds) = n.bounds() else {
                continue;
            };
            let ((x, y), (r, b)) = self.view.area(bounds);
            let u = ((2. * p.0 - x - r) / (r - x).max(1.)).abs();
            let v = ((2. * p.1 - y - b) / (b - y).max(1.)).abs();
            let inside = match n.kind() {
                NodeKind::CallActivity(flow_domain::CallKind::Process) | NodeKind::SubProcess => {
                    u.max(v) <= 1.
                        && (n.collapsed()
                            || p.1 - y <= headings.height(n, self.view.scale()).clamp(2., 24.)
                            || b - p.1 <= 10.
                            || p.0 - x <= 7.
                            || r - p.0 <= 7.)
                }
                NodeKind::Boundary(_)
                | NodeKind::Intermediate(_)
                | NodeKind::SignalStart
                | NodeKind::MessageStart
                | NodeKind::ConditionalStart
                | NodeKind::TimerStart
                | NodeKind::SignalEnd
                | NodeKind::MessageEnd
                | NodeKind::ErrorEnd
                | NodeKind::EscalationEnd
                | NodeKind::TerminateEnd
                | NodeKind::Start
                | NodeKind::End => u * u + v * v <= 1.,
                NodeKind::Inclusive
                | NodeKind::EventBased
                | NodeKind::Exclusive
                | NodeKind::Parallel => u + v <= 1.,
                NodeKind::Pool if n.internal_pool() => {
                    pool_hit(p, ((x, y), (r, b)), n.name().is_some_and(|s| !s.is_empty()))
                }
                NodeKind::CallActivity(
                    flow_domain::CallKind::Unspecified
                    | flow_domain::CallKind::Task
                    | flow_domain::CallKind::UserTask,
                )
                | NodeKind::Pool
                | NodeKind::Task
                | NodeKind::UserTask
                | NodeKind::ServiceTask
                | NodeKind::ManualTask
                | NodeKind::BusinessRuleTask
                | NodeKind::ScriptTask
                | NodeKind::SendTask
                | NodeKind::ReceiveTask => u.max(v) <= 1.,
            };
            if inside {
                return Some(n);
            }
        }
        None
    }
    pub(crate) fn hit(&self, at: (i32, i32)) -> Option<ElementId> {
        if let Some(note) = self.note_at(at) {
            return Some(note);
        }
        if let Some(node) = self.node_at(at) {
            return Some(node.id().clone());
        }
        let p = (at.0 as f32, at.1 as f32);
        if self.tool != Tool::Connect
            && let Some(item) = self.sheet.process.data_shapes().rev().find(|item| {
                item.bounds().is_some_and(|b| {
                    let ((x, y), (r, b)) = self.view.area(b);
                    (x..=r).contains(&p.0) && (y..=b).contains(&p.1)
                })
            })
        {
            return Some(item.id().clone());
        }
        self.line_hit(p).or_else(|| {
            crate::projection::lane_headers(&self.sheet.process)
                .find(|(lane, width, outer)| {
                    if *outer {
                        return false;
                    }
                    let ((x, y), (r, b)) = self.view.lane_header(lane, *width);
                    p.0 >= x && p.0 < r && p.1 >= y && p.1 < b
                })
                .map(|(l, _, _)| l.id().clone())
        })
    }
    fn line_hit(&self, at: (f32, f32)) -> Option<ElementId> {
        let p = &self.sheet.process;
        let screen = |w: &Waypoint| self.view.screen(w.x(), w.y());
        let hit = |layout: &flow_domain::EdgeLayout| {
            layout
                .points()
                .windows(2)
                .any(|w| near(at, screen(&w[0]), screen(&w[1])))
        };
        if self.tool != Tool::Connect {
            if let Some(line) = p
                .visible_artifacts()
                .filter(|a| a.layout().is_some_and(hit))
                .last()
            {
                return Some(line.id().clone());
            }
            if let Some(link) = self.data_link().filter(|l| hit(&l.layout)) {
                return Some(link.id.clone());
            }
            if let Some(link) = p.visible_data_links().rev().find(|l| hit(&l.layout)) {
                return Some(link.id.clone());
            }
        }
        p.visible_flows()
            .rev()
            .find(|f| f.layout().is_some_and(hit))
            .map(|f| f.id().clone())
    }
    pub(crate) fn press(&mut self, point: (i32, i32)) {
        let handle = self.handle_at(point);
        let connect = handle.is_some()
            || (self.tool == Tool::Connect && self.source.is_none() && !self.sheet.read_only());
        let target = if self.resize_handle(point) {
            self.selected.clone()
        } else if connect {
            handle.or_else(|| self.node_at(point).map(|n| n.id().clone()))
        } else {
            self.hit(point)
        };
        self.notice = "";
        self.drag = Some(Gesture::new(point, target, connect));
        self.cursor = point;
    }
    pub(crate) fn motion(&mut self, point: (i32, i32)) {
        self.cursor = point;
        if let Some(mut drag) = self.drag.take() {
            drag.update(point);
            drag.preview = self.drag_preview(&drag);
            self.drag = Some(drag);
        }
    }
    pub(crate) fn release(&mut self, point: (i32, i32)) -> bool {
        self.motion(point);
        let Some(drag) = self.drag.take() else {
            return false;
        };
        if drag.connect {
            if !drag.moved() {
                return self.tool == Tool::Connect;
            }
            self.drop_connection(drag);
            return false;
        }
        if !drag.moved() || self.tool != Tool::Select {
            return true;
        }
        let delta = (point.0 - drag.start.0, point.1 - drag.start.1);
        if let Some(id) = &drag.target {
            let resize = self.resize_handle(drag.start);
            self.selected = Some(id.clone());
            match drag.preview {
                Some(DragPreview::Shape(b, _)) if resize => {
                    self.resize_note(id, b.width(), b.height())
                }
                Some(DragPreview::Shape(b, _)) => {
                    self.apply(Drawing::Edit(Edit::Move {
                        id,
                        x: b.origin().x(),
                        y: b.origin().y(),
                    }));
                }
                Some(DragPreview::Route(layout, pos, _)) => {
                    let points = layout.points();
                    self.bend = points[1..points.len() - 1]
                        .iter()
                        .position(|w| (w.x(), w.y()) == pos)
                        .unwrap_or(0);
                    self.apply(Drawing::Edit(Edit::SetBends {
                        id,
                        bends: &points[1..points.len() - 1],
                    }));
                }
                None => {}
            }
        } else {
            self.view.pan(delta);
        }
        false
    }
    pub(crate) fn placement_center(&self) -> (f64, f64) {
        let point = self.view.document(self.cursor);
        if self.view.grid.enabled() && !self.free_move {
            self.view.grid_point(point)
        } else {
            point
        }
    }

    fn on_grid(&self, (x, y): (f64, f64), guides: &Alignment, (dx, dy): (f64, f64)) -> (f64, f64) {
        if !self.view.grid.enabled() {
            return (x, y);
        }
        let (gx, gy) = self.view.grid_point((x + dx, y + dy));
        (
            if guides.vertical.is_some() {
                x
            } else {
                gx - dx
            },
            if guides.horizontal.is_some() {
                y
            } else {
                gy - dy
            },
        )
    }

    fn aligned_bend(&self, raw: (f64, f64), a: &Waypoint, b: &Waypoint) -> ((f64, f64), Alignment) {
        if self.free_move {
            return (raw, Alignment::NONE);
        }
        let (pos, guides) = Alignment::bend(raw, a, b, self.view.scale());
        let snapped = self.on_grid(pos, &guides, (0., 0.));
        if [a, b].iter().any(|p| snapped == (p.x(), p.y())) {
            return (raw, Alignment::NONE);
        }
        (snapped, guides)
    }
    fn drag_preview(&self, drag: &Gesture) -> Option<DragPreview> {
        if drag.connect
            || !drag.moved()
            || self.tool != Tool::Select
            || self.sheet.read_only()
            || self.sheet.status != crate::FileStatus::Idle
        {
            return None;
        }
        let id = drag.target.as_ref()?;
        let p = &self.sheet.process;
        if p.names_only() && p.data_link(id).is_none() {
            return None;
        }
        if let Some(b) = p.annotation(id).and_then(flow_domain::Artifact::bounds) {
            let delta = (drag.last.0 - drag.start.0, drag.last.1 - drag.start.1);
            let (x, y) = self.moved_origin(b, delta);
            let origin = b.origin();
            let (min_w, min_h) = flow_domain::Artifact::NOTE_MIN;
            let area = if self.resize_handle(drag.start) {
                Bounds::new(
                    origin.x(),
                    origin.y(),
                    (b.width() + x - origin.x()).max(min_w),
                    (b.height() + y - origin.y()).max(min_h),
                )
            } else {
                Bounds::new(x, y, b.width(), b.height())
            };
            return Some(DragPreview::Shape(area.ok()?, Alignment::NONE));
        }
        let node = p.nodes().iter().find(|n| n.id() == id);
        if let Some(b) = node.and_then(|n| n.bounds()).or_else(|| {
            self.sheet
                .process
                .data_shapes()
                .find(|d| d.id() == id)?
                .bounds()
        }) {
            let delta = (drag.last.0 - drag.start.0, drag.last.1 - drag.start.1);
            let (x, y) = self.moved_origin(b, delta);
            let raw = Bounds::new(x, y, b.width(), b.height()).ok()?;
            if self.free_move {
                return Some(DragPreview::Shape(raw, Alignment::NONE));
            }
            let previous = if let Some(DragPreview::Shape(_, guides)) = &drag.preview {
                guides
            } else {
                &Alignment::NONE
            };
            let others = p
                .visible_nodes()
                .filter(|n| n.id() != id && n.parent() == node.and_then(|n| n.parent()));
            let ((x, y), guides) = previous.shape(&raw, others, self.view.scale());
            let (x, y) = self.on_grid((x, y), &guides, (b.width() / 2., b.height() / 2.));
            let snapped = Bounds::new(x, y, b.width(), b.height()).ok()?;
            return Some(DragPreview::Shape(snapped, guides));
        }
        self.bend_preview(id, drag)
    }
    fn bend_preview(&self, id: &ElementId, drag: &Gesture) -> Option<DragPreview> {
        let p = &self.sheet.process;
        let layout = p
            .data_link(id)
            .map(|l| &l.layout)
            .or_else(|| p.flows().iter().find(|f| f.id() == id)?.layout())?;
        let mut points = layout.points().to_vec();
        let end = points.len() - 1;
        let at = (drag.start.0 as f32, drag.start.1 as f32);
        let screen = |p: &Waypoint| self.view.screen(p.x(), p.y());
        let raw = self.view.document(drag.last);
        let point = Waypoint::new(raw.0, raw.1).ok()?;
        let index = if let Some(i) = points[1..end]
            .iter()
            .position(|p| near(at, screen(p), screen(p)))
        {
            points[i + 1] = point;
            i + 1
        } else {
            let i = points
                .windows(2)
                .position(|w| near(at, screen(&w[0]), screen(&w[1])))?;
            points.insert(i + 1, point);
            i + 1
        };
        let layout = p.bend_layout(id, &points[1..points.len() - 1]).ok()?;
        let pts = layout.points();
        let (pos, guides) = self.aligned_bend(raw, &pts[index - 1], &pts[index + 1]);
        if pos != raw {
            points[index] = Waypoint::new(pos.0, pos.1).ok()?;
            let snapped = p.bend_layout(id, &points[1..points.len() - 1]).ok()?;
            // 吸着で端点が別の辺へ移った場合、消えた接点をガイドにしない。
            let next = snapped.points();
            let (confirmed, lines) = self.aligned_bend(raw, &next[index - 1], &next[index + 1]);
            if confirmed != pos {
                return Some(DragPreview::Route(layout, raw, Alignment::NONE));
            }
            return Some(DragPreview::Route(snapped, pos, lines));
        }
        Some(DragPreview::Route(layout, pos, guides))
    }
    fn moved_origin(&self, b: &Bounds, delta: (i32, i32)) -> (f64, f64) {
        (
            b.origin().x() + f64::from(delta.0) / self.view.scale(),
            b.origin().y() + f64::from(delta.1) / self.view.scale(),
        )
    }
    pub(crate) fn route_preview(&self, id: &ElementId) -> Option<&flow_domain::EdgeLayout> {
        let drag = self.drag.as_ref()?;
        if drag.target.as_ref() != Some(id) {
            return None;
        }
        match drag.preview.as_ref()? {
            DragPreview::Shape(..) => None,
            DragPreview::Route(layout, ..) => Some(layout),
        }
    }
    pub(super) fn nudge(&mut self, delta: (i32, i32)) {
        if self.sheet.read_only() || self.sheet.process.names_only() {
            return;
        }
        let Some(bounds) = self
            .node()
            .and_then(|n| n.bounds())
            .or_else(|| self.data_reference()?.bounds())
            .or_else(|| self.note_bounds())
        else {
            return;
        };
        let Some(id) = self.selected.clone() else {
            return;
        };
        let (x, y) = self.moved_origin(bounds, delta);
        self.apply(Drawing::Edit(Edit::Move { id: &id, x, y }));
    }
    fn click_data(&mut self, value: Option<&str>) {
        let existing = self.sharing.clone();
        let Some(name) = value else { return };
        let (x, y) = self.placement_center();
        let name = (!name.is_empty()).then_some(name);
        let edit = if self.tool == Tool::DataStore {
            let (w, h) = flow_domain::DataPlacement::STORE_SIZE;
            Edit::PlaceStore {
                name,
                x: x - w / 2.,
                y: y - h / 2.,
            }
        } else if let Some(object) = existing.as_ref() {
            let (w, h) = flow_domain::DataPlacement::SIZE;
            Edit::PlaceReference {
                object,
                name,
                x: x - w / 2.,
                y: y - h / 2.,
            }
        } else {
            let (w, h) = flow_domain::DataPlacement::SIZE;
            Edit::PlaceData(flow_domain::DataPlacement {
                name,
                state: None,
                collection: false,
                x: x - w / 2.,
                y: y - h / 2.,
            })
        };
        if self.apply(Drawing::Edit(edit)) {
            self.selected = self.sheet.process.data().last().map(|d| d.id().clone());
        }
    }
    pub(super) fn click(&mut self, value: Option<&str>) {
        if self.tool == Tool::Annotation {
            return self.place_note(value);
        }
        if matches!(self.tool, Tool::DataObject | Tool::DataStore) {
            return self.click_data(value);
        }
        if let Tool::Place(kind) = self.tool {
            let (x, y) = self.placement_center();
            let Ok(b) = kind.initial_bounds(0., 0.) else {
                return;
            };
            let edit = Edit::Place {
                kind,
                name: value,
                x: x - b.width() / 2.,
                y: y - b.height() / 2.,
            };
            self.place_and_select(edit);
            return;
        }
        self.pick(self.hit(self.cursor));
    }
    pub(crate) fn place_and_select(&mut self, edit: Edit<'_>) {
        let previous = self.sheet.process.clone();
        if self.apply(Drawing::Edit(edit)) {
            self.selected = self
                .sheet
                .process
                .nodes()
                .iter()
                .zip(
                    previous
                        .nodes()
                        .iter()
                        .map(Some)
                        .chain(core::iter::once(None)),
                )
                .find(|(n, old)| old.is_none_or(|prior| prior.id() != n.id()))
                .map(|(n, _)| n)
                .map(|n| n.id().clone());
        }
    }
    pub(crate) fn pick(&mut self, id: Option<ElementId>) {
        self.notice = "";
        if self.tool == Tool::Associate {
            return self.associate(id);
        }
        self.selected = id;
        self.pick_bend();
        if self.tool != Tool::Connect {
            return;
        }
        let Some(node) = self.node() else {
            self.notice = self.text().pick_node;
            return;
        };
        let to = node.id().clone();
        if let Some(from) = self.source.clone() {
            self.connect_nodes(&from, &to);
        } else if node.kind().can_start_connection() {
            self.source = Some(to);
        } else {
            self.notice = self.text().end_source;
        }
    }
}

#[test]
fn read_only_canvas_allows_selection_but_never_dispatches_drag_or_nudge()
-> Result<(), flow_domain::InvalidId> {
    use flow_domain::{FlowNode, Process};
    let id = ElementId::parse("a")?;
    let bounds = NodeKind::Task.initial_bounds(0., 0.);
    assert!(bounds.is_ok());
    if let Ok(area) = bounds {
        let node = FlowNode::new(id.clone(), NodeKind::Task, Some("申請".into())).with_bounds(area);
        let p = Process::new(None, None, alloc::vec![])
            .with_nodes(alloc::vec![node])
            .into_review_only();
        let mut e = Editor::new(
            crate::Sheet::new(p, false, false),
            alloc::boxed::Box::new(|_, _| Err("unexpected edit")),
        );
        e.press((164, 108));
        assert!(!e.release((212, 110)));
        assert_eq!(e.selected, Some(id));
        assert!(e.connection_handles().is_none());
        e.nudge((5, 0));
        assert!(e.notice.is_empty());
        for tool in [
            Tool::Save,
            Tool::SaveAs,
            Tool::Print,
            Tool::Delete,
            Tool::Name,
            Tool::Place(NodeKind::Task),
            Tool::Connect,
            Tool::AddLane,
            Tool::LaneUp,
            Tool::LaneDown,
            Tool::Align,
            Tool::Grid,
            Tool::Spacing,
            Tool::Straighten,
        ] {
            assert!(!e.available(tool));
        }
        assert!(e.available(Tool::ZoomIn));
    }
    Ok(())
}

#[test]
fn canvas_drag_has_threshold_and_cancel_keeps_the_view() {
    let process = flow_domain::Process::new(None, None, alloc::vec![]);
    let sheet = crate::Sheet::new(process, false, false);
    let mut e = Editor::new(sheet, alloc::boxed::Box::new(|_, _| Err("unexpected edit")));
    let at = (300, 220);
    let before = e.view.document(at);
    e.press(at);
    assert!(e.release((303, 223)));
    e.press(at);
    e.motion((400, 240));
    e.cancel();
    assert!(!e.release((400, 240)));
    assert_eq!(e.view.document(at), before);
    e.press(at);
    assert!(!e.release((400, 240)));
    e.view.zoom_at(50, (400, 240));
    assert_eq!(e.view.screen(before.0, before.1), (400., 240.));
    assert!(e.notice.is_empty());
}

#[test]
fn line_hits_stop_at_the_segment_ends() {
    let segment = |p| near(p, (30., 40.), (30., 90.));
    assert!(segment((35., 70.)));
    assert!(!segment((36., 70.)));
    assert!(!segment((30., 96.)));
}

#[cfg(test)]
mod tests;
