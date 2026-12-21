pub(super) type Area = ((f32, f32), (f32, f32));
pub(super) type PlacedText = ((f32, f32), alloc::rc::Rc<mltg::TextLayout>);
/// None は線と一緒に描いた条件記号を選択に使う。
pub(super) type Caption = Option<alloc::rc::Rc<mltg::TextLayout>>;
const GAP: f32 = 4.;

pub(super) fn diamond(
    kind: crate::route_kind::RouteKind,
    line: Option<&flow_domain::EdgeLayout>,
    view: &crate::viewport::Viewport,
) -> Option<Area> {
    if kind != crate::route_kind::RouteKind::Conditional {
        return None;
    }
    start_area(kind, line?, view)
}

#[test]
fn only_a_visible_condition_diamond_replaces_a_displaced_caption()
-> Result<(), flow_domain::LayoutRejection> {
    use crate::route_kind::RouteKind;
    use flow_domain::{EdgeLayout, Waypoint};
    let mut view = crate::viewport::Viewport::initial();
    view.zoom = 40;
    let line = EdgeLayout::new(alloc::vec![
        Waypoint::new(0., 0.)?,
        Waypoint::new(115., 0.)?
    ])?;
    let (x, y) = view.screen(0., 0.);
    let target = diamond(RouteKind::Conditional, Some(&line), &view);
    assert!(target.is_some_and(|a| contains(a, (x as i32 + 17, y as i32))));
    assert!(!target.is_some_and(|a| contains(a, (x as i32 + 17, y as i32 + 28))));
    assert!(diamond(RouteKind::Conditional, None, &view).is_none());
    for kind in [RouteKind::Regular, RouteKind::Default, RouteKind::Message] {
        assert!(diamond(kind, Some(&line), &view).is_none());
    }
    Ok(())
}

pub(super) fn start_area(
    kind: crate::route_kind::RouteKind,
    line: &flow_domain::EdgeLayout,
    view: &crate::viewport::Viewport,
) -> Option<Area> {
    let points = line.points().iter().map(|p| {
        let (x, y) = view.screen(p.x(), p.y());
        (f64::from(x), f64::from(y))
    });
    let mut vertices = kind.vertices(points).map(|(x, y)| (x as f32, y as f32));
    let first = vertices.next()?;
    Some(vertices.fold((first, first), |((l, t), (r, b)), (x, y)| {
        ((l.min(x), t.min(y)), (r.max(x), b.max(y)))
    }))
}

#[test]
fn sequence_marker_keeps_a_compact_branch_label_on_its_route()
-> Result<(), flow_domain::LayoutRejection> {
    use crate::route_kind::RouteKind;
    use flow_domain::{EdgeLayout, Waypoint};
    let mut view = crate::viewport::Viewport::initial();
    view.zoom = 40;
    let line = EdgeLayout::new(alloc::vec![
        Waypoint::new(224., 212.)?,
        Waypoint::new(409., 320.)?
    ])?;
    let marker = start_area(RouteKind::Default, &line, &view);
    assert!(marker.is_some());
    assert!(start_area(RouteKind::Regular, &line, &view).is_none());
    if let Some(area) = marker {
        let gate = (view.screen(160., 180.), view.screen(224., 244.));
        let task = (view.screen(340., 175.), view.screen(478., 251.));
        let used = [gate, task, area];
        let center = view.screen(282., 212.5);
        let (x, y) = label_origin(center, (18., 16.), &used);
        assert!(inline(center, ((x, y), (x + 18., y + 16.)), &used));
        assert!(area.1.0 + GAP <= x);
    }
    Ok(())
}

/// 端で折り返す幅を絞り、同じ高さの隣の工程に文字を寄せ過ぎない。
pub(super) fn implicit_width(((l, _), (r, _)): Area, [x, _, w, _]: [i32; 4]) -> f32 {
    let left = x as f32;
    let right = left + w as f32;
    if l < left || r > right {
        return 112.;
    }
    let center = (l + r) * 0.5;
    (2. * ((center - left).min(right - center) - GAP)).clamp(96., 112.)
}

pub(super) fn branch_origin(area: Area, width: f32, clip: [i32; 4], dx: f32) -> (f32, f32) {
    let (x, y) = implicit_origin(area, width, clip);
    if dx == 0. {
        return (x, y);
    }
    let ((l, _), (r, _)) = area;
    let center = (l + r - width) * 0.5;
    let start = clip[0] as f32;
    let end = start + clip[2] as f32;
    if l < start || r > end {
        return (center + dx, y);
    }
    for left in [center + dx, center - dx] {
        if left >= start + GAP && left + width <= end - GAP {
            return (left, y);
        }
    }
    (x, y)
}

#[test]
fn gateway_heading_changes_side_only_at_canvas_edge() {
    let area = ((100., 10.), (140., 50.));
    assert_eq!(branch_origin(area, 40., [0, 0, 220, 100], -26.), (74., 54.));
    assert_eq!(
        branch_origin(area, 40., [90, 0, 150, 100], -26.),
        (126., 54.)
    );
    assert_eq!(branch_origin(area, 40., [0, 0, 220, 100], 0.), (100., 54.));
}

/// 図形を横にスクロールしたとき、画面の端に名称だけを残さない。
pub(super) fn implicit_origin(
    ((l, _), (r, b)): Area,
    width: f32,
    [x, _, w, _]: [i32; 4],
) -> (f32, f32) {
    let start = x as f32;
    let end = start + w as f32;
    let center = (l + r - width) * 0.5;
    let left = if l >= start && r <= end && w as f32 >= width + 2. * GAP {
        center.clamp(start + GAP, end - GAP - width)
    } else {
        center
    };
    (left, b + GAP)
}

#[test]
fn implicit_width_tracks_available_space() {
    let clip = [120, 70, 360, 320];
    let width = |x| implicit_width(((x, 240.), (x + 22., 262.)), clip);
    assert_eq!(width(433.), 96.);
    assert_eq!(width(145.), 96.);
    assert_eq!(width(250.), 112.);
    assert_eq!(width(510.), 112.);
}

#[test]
fn implicit_origin_keeps_visible_edges_and_follows_pan() {
    let clip = [120, 70, 360, 320];
    let at = |x| implicit_origin(((x, 240.), (x + 22., 262.)), 90., clip);
    assert_eq!(at(124.), (124., 266.));
    assert_eq!(at(430.), (386., 266.));
    assert_eq!(at(250.), (216., 266.));
    assert_eq!(at(10.), (-24., 266.));
    assert_eq!(at(560.), (526., 266.));
    assert_eq!(at(119.), (85., 266.));
    assert_eq!(
        implicit_origin(((5., 4.), (15., 14.)), 40., [0, 0, 18, 20]),
        (-10., 18.)
    );
}

pub(super) fn centered((x, y): (f32, f32), text: &mltg::TextLayout) -> Area {
    let (w, h) = (text.size().width * 0.5 + 6., text.size().height * 0.5 + 2.);
    ((x - w, y - h), (x + w, y + h))
}

/// 図形の外を指定したラベルが縮小時に重なった分だけ離す。
pub(super) fn outside_label(((l, t), (r, b)): Area, ((x, y), (right, bottom)): Area) -> Area {
    if r <= x || l >= right || b <= y || t >= bottom {
        return ((l, t), (r, b));
    }
    let (cx, cy) = ((l + r) / 2., (t + b) / 2.);
    let (dx, dy) = if cy >= bottom {
        (0., bottom + GAP - t)
    } else if cy <= y {
        (0., y - GAP - b)
    } else if cx >= right {
        (right + GAP - l, 0.)
    } else if cx <= x {
        (x - GAP - r, 0.)
    } else {
        (0., 0.)
    };
    ((l + dx, t + dy), (r + dx, b + dy))
}

pub(super) fn clear_headers(area: Area, headers: &[Area], used: &[Area]) -> Area {
    let ((l, t), (r, b)) = area;
    if !headers
        .iter()
        .any(|&((a, c), (d, e))| l < d && r > a && t < e && b > c)
    {
        return area;
    }
    let (w, h) = (r - l, b - t);
    let (x, y) = label_origin(((l + r) * 0.5, (t + b) * 0.5), (w, h), used);
    ((x, y), (x + w, y + h))
}

#[test]
fn lane_heading_leaves_event_name_clear() {
    let header = ((10., 0.), (46., 210.));
    let area = ((33., 70.), (90., 86.));
    assert_eq!(
        clear_headers(area, &[header], &[header]),
        ((50., 70.), (107., 86.))
    );
    let free = ((33., 215.), (90., 231.));
    assert_eq!(clear_headers(free, &[header], &[header]), free);
}

pub(super) fn boundary_label(
    center: Option<(f32, f32)>,
    (frame, host): (Area, Area),
    text: &mltg::TextLayout,
    used: &[Area],
) -> Area {
    let ((l, t), (r, b)) = centered((0., 0.), text);
    let (w, h) = (r - l, b - t);
    let at = boundary_center(center, (frame, host), (w, h));
    let (x, y) = label_origin(at, (w, h), used);
    ((x, y), (x + w, y + h))
}

fn boundary_center(
    center: Option<(f32, f32)>,
    (frame, host): (Area, Area),
    (w, h): (f32, f32),
) -> (f32, f32) {
    let ((l, t), (r, b)) = frame;
    let ((left, top), (right, bottom)) = host;
    let (cx, cy) = ((l + r) * 0.5, (t + b) * 0.5);
    let (x, y) = center.unwrap_or((cx, cy));
    let horizontal = crate::projection::side_edge(
        (cx.into(), cy.into()),
        [left, top, right, bottom].map(f64::from),
    );
    if horizontal {
        let x = if cx < (left + right) * 0.5 {
            x.min(l - GAP - w * 0.5)
        } else {
            x.max(r + GAP + w * 0.5)
        };
        let y = if y <= cy {
            y.min(cy - GAP - h * 0.5)
        } else {
            y.max(cy + GAP + h * 0.5)
        };
        (x, y)
    } else {
        let x = if x <= cx {
            x.min(cx - GAP - w * 0.5)
        } else {
            x.max(cx + GAP + w * 0.5)
        };
        let y = if cy < (top + bottom) * 0.5 {
            y.min(t - GAP - h * 0.5)
        } else {
            y.max(b + GAP + h * 0.5)
        };
        (x, y)
    }
}

#[test]
fn boundary_names_stay_clear_of_activity_and_exit() {
    let host = ((0., 0.), (100., 60.));
    let size = (40., 20.);
    let upper = ((40., -10.), (60., 10.));
    let lower = ((40., 50.), (60., 70.));
    let left = ((-10., 20.), (10., 40.));
    let right = ((90., 20.), (110., 40.));
    assert_eq!(boundary_center(None, (upper, host), size), (26., -24.));
    assert_eq!(boundary_center(None, (lower, host), size), (26., 84.));
    assert_eq!(boundary_center(None, (left, host), size), (-34., 16.));
    assert_eq!(boundary_center(None, (right, host), size), (134., 16.));
    assert_eq!(
        boundary_center(Some((53., -12.)), (upper, host), size),
        (74., -24.)
    );
    assert_eq!(
        boundary_center(Some((115., 88.)), (right, host), size),
        (134., 88.)
    );
    assert_eq!(
        boundary_center(Some((140., 85.)), (lower, host), size),
        (140., 85.)
    );
}

/// 斜めに置かれたゲートウェイ名は中央を通る縦線の同じ側に保つ。
pub(super) fn gateway_label(area: Area, frame: Area, used: &[Area]) -> Area {
    let placed = outside_label(area, frame);
    if placed == area {
        return area;
    }
    let ((l, t), (r, b)) = placed;
    let ((x, y), (right, bottom)) = frame;
    let mid = (x + right) * 0.5;
    let center = (l + r) * 0.5;
    let dx = if center <= x {
        (mid - GAP - r).min(0.)
    } else if center >= right {
        (mid + GAP - l).max(0.)
    } else {
        return placed;
    };
    if t < bottom && b > y {
        return placed;
    }
    clear_vertical(((l + dx, t), (r + dx, b)), t >= bottom, used)
}

fn clear_vertical(((l, t), (r, b)): Area, below: bool, used: &[Area]) -> Area {
    let mut dy = 0.;
    for &((a, c), (d, e)) in used {
        if l < d + GAP && r > a - GAP && t < e + GAP && b > c - GAP {
            if below {
                dy = f32::max(dy, e + GAP - t);
            } else {
                dy = f32::min(dy, c - GAP - b);
            }
        }
    }
    if dy.abs() > b - t + GAP {
        return ((l, t), (r, b));
    }
    ((l, t + dy), (r, b + dy))
}

#[test]
fn gateway_label_avoids_vertical_branch_and_neighbors() {
    let frame = ((270., 217.), (292., 239.));
    let label = ((232., 229.), (294., 261.));
    let task = ((198., 211.), (239., 245.));
    let moved = gateway_label(label, frame, &[task, frame]);
    assert_eq!(moved, ((215., 249.), (277., 281.)));
    assert!(contains(moved, (244, 264)));
    assert!(!contains(moved, (281, 265)));
    assert_eq!(gateway_label(label, frame, &[frame, task]), moved);
    let upper = ((269., 196.), (331., 228.));
    assert_eq!(
        gateway_label(upper, frame, &[]),
        ((285., 181.), (347., 213.))
    );
}

#[test]
fn gateway_label_preserves_inside_or_clear_positions() {
    let frame = ((270., 217.), (292., 239.));
    for area in [
        ((248., 210.), (312., 248.)),
        ((232., 248.), (294., 280.)),
        ((320., 200.), (400., 240.)),
    ] {
        assert_eq!(gateway_label(area, frame, &[frame]), area);
    }
}

#[test]
fn outside_label_clears_circle_only_when_needed() {
    let circle = ((20., 20.), (40., 40.));
    let inside = ((22., 22.), (38., 38.));
    let far = ((10., 55.), (50., 81.));
    assert_eq!(outside_label(far, circle), far);
    assert_eq!(outside_label(inside, circle), inside);
    assert_eq!(
        outside_label(((10., 36.), (50., 60.)), circle),
        ((10., 44.), (50., 68.))
    );
    assert_eq!(
        outside_label(((10., 0.), (50., 24.)), circle),
        ((10., -8.), (50., 16.))
    );
    assert_eq!(
        outside_label(((39., 20.), (55., 40.)), circle),
        ((44., 20.), (60., 40.))
    );
    assert_eq!(
        outside_label(((4., 20.), (22., 40.)), circle),
        ((-2., 20.), (16., 40.))
    );
}

pub(super) fn branch_number(origin: &flow_domain::FlowSource) -> Option<core::num::NonZeroUsize> {
    use flow_domain::FlowSource;
    match origin {
        FlowSource::Branch { outgoing, .. } => *outgoing,
        FlowSource::Node(_) | FlowSource::ActivityDefault(_) => None,
    }
}

pub(super) fn compact_condition(
    origin: &flow_domain::FlowSource,
    text: &crate::canvas_text::CanvasText,
) -> alloc::string::String {
    match branch_number(origin) {
        Some(order) => alloc::format!("{} {order}…", text.branch),
        None => alloc::format!("{}…", text.condition),
    }
}

#[test]
fn compact_condition_keeps_branch_number_in_the_drawing_language() -> Result<(), &'static str> {
    use crate::Language;
    use core::num::NonZeroUsize;
    use flow_domain::{BranchRole, ElementId, FlowSource};
    let id = ElementId::parse("choice").map_err(|_| "id")?;
    let source = FlowSource::Branch {
        id: id.clone(),
        role: BranchRole::Regular,
        document: NonZeroUsize::MIN,
        outgoing: NonZeroUsize::new(2),
    };
    let plain = FlowSource::Node(id);
    assert_eq!(branch_number(&source), NonZeroUsize::new(2));
    assert_eq!(branch_number(&plain), None);
    assert_eq!(compact_condition(&source, Language::Ja.text()), "分岐 2…");
    assert_eq!(compact_condition(&source, Language::De.text()), "Zweig 2…");
    assert_eq!(compact_condition(&plain, Language::En.text()), "Condition…");
    for language in Language::ALL {
        let text = language.text();
        assert!(compact_condition(&source, text).ends_with(" 2…"));
        assert!(compact_condition(&plain, text).starts_with(text.condition));
    }
    Ok(())
}

// 各行で、工程・先に配置したラベルと重なる左端の範囲をまとめる。
fn nearest_left(x: f32, blocked: &mut [(f32, f32)]) -> f32 {
    if !blocked.iter().any(|&(l, r)| l < x && x < r) {
        return x;
    }
    blocked.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let (mut left, mut right) = blocked[0];
    for &(l, r) in &blocked[1..] {
        if l < right {
            right = right.max(r);
        } else if right <= x {
            (left, right) = (l, r);
        } else {
            break;
        }
    }
    if x - left <= right - x { left } else { right }
}

pub(super) fn label_origin((x, y): (f32, f32), (w, h): (f32, f32), used: &[Area]) -> (f32, f32) {
    let (x, y) = (x - w / 2., y - h / 2.);
    let mut best = (x, y);
    let mut distance = f32::INFINITY;
    let mut blocked = alloc::vec::Vec::new();
    // 経路の中央から上下へ探す。横の移動量は固定せず、障害物の端に合わせる。
    let offsets = core::iter::once(0.).chain((1..=32).flat_map(|n| {
        let dy = GAP * n as f32;
        [-dy, dy]
    }));
    for dy in offsets {
        if dy * dy >= distance {
            break;
        }
        let top = y + dy;
        blocked.clear();
        blocked.extend(used.iter().filter_map(|&((l, t), (r, b))| {
            (top < b + GAP && top + h > t - GAP).then_some((l - w - GAP, r + GAP))
        }));
        let left = nearest_left(x, &mut blocked);
        let cost = (left - x) * (left - x) + dy * dy;
        if cost < distance {
            best = (left, top);
            distance = cost;
        }
    }
    best
}

#[test]
fn expense_condition_stays_on_the_diagonal_at_multiple_scales() {
    for zoom in [0.8, 1., 1.11, 1.5] {
        let gateway = ((345. * zoom, 169. * zoom), (409. * zoom, 233. * zoom));
        let task = ((470. * zoom, 74. * zoom), (608. * zoom, 150. * zoom));
        let center = (439.5 * zoom, 156.5 * zoom);
        let size = (104., 22.);
        let (x, y) = label_origin(center, size, &[gateway, task]);
        assert!(x + size.0 <= task.0.0 - GAP);
        assert!(y + size.1 <= gateway.0.1 - GAP);
        assert!(x <= center.0 && center.0 <= x + size.0);
        assert!(y <= center.1 && center.1 <= y + size.1);
        assert_eq!(label_origin(center, size, &[task, gateway]), (x, y));
    }
}

#[test]
fn overlapping_obstacles_use_the_nearest_free_edge() {
    assert_eq!(
        nearest_left(14., &mut [(12., 21.), (18., 25.), (7., 13.)]),
        7.
    );
    assert_eq!(nearest_left(12., &mut [(10., 12.), (12., 20.)]), 12.);
    assert_eq!(
        nearest_left(12., &mut [(-4., 0.), (9., 14.), (19., 26.)]),
        14.
    );
}

#[test]
fn a_route_caption_avoids_the_adjacent_task() {
    let center = (240., 140.);
    let size = (116., 24.);
    assert_eq!(label_origin(center, size, &[]), (182., 128.));
    let (x, y) = label_origin(center, size, &[((278., 92.), (410., 162.))]);
    assert!(x + size.0 <= 274.);
    assert_eq!(y, 128.);
    let (_, top) = label_origin(
        center,
        size,
        &[((278., 92.), (410., 162.)), ((120., 152.), (200., 216.))],
    );
    assert!((top + 12. - 140.).abs() <= 8.);
}

pub(super) fn inline((x, y): (f32, f32), ((l, t), (r, b)): Area, nodes: &[Area]) -> bool {
    if x < l || x > r || y < t || y > b {
        return false;
    }
    // 複数行の両側には線と矢印をたどる余地を残す。
    b - t < 30.
        || !nodes
            .iter()
            .any(|&((a, c), (d, e))| t < e && b > c && l < d + 14. && r > a - 14.)
}

#[test]
fn a_crowded_caption_must_not_jump_onto_the_next_branch() {
    let nodes = [((0., 80.), (60., 140.)), ((220., 40.), (340., 112.))];
    let area = ((80., 60.), (200., 100.));
    assert!(inline((140., 80.), area, &nodes));
    assert!(!inline((140., 130.), area, &nodes));
    assert!(!inline((140., 80.), ((92., 60.), (212., 100.)), &nodes));
    assert!(inline((140., 80.), ((110., 70.), (170., 90.)), &nodes));
}

pub(super) fn contains(((l, t), (r, b)): Area, (x, y): (i32, i32)) -> bool {
    (l..r).contains(&(x as f32)) && (t..b).contains(&(y as f32))
}

#[test]
fn label_picking_uses_the_entire_drawn_rect_without_its_outer_edge() {
    let rect = ((120.5, 89.5), (230., 128.));
    assert!(contains(rect, (121, 90)));
    assert!(contains(rect, (229, 127)));
    assert!(!contains(rect, (120, 90)));
    assert!(!contains(rect, (230, 127)));
    assert!(!contains(rect, (229, 128)));
}
