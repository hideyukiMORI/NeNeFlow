use super::{LIMIT, escape};
use crate::projection::{LoopLayout, caption, lane_headers};
use alloc::{format, string::String};
use flow_domain::{Bounds, FlowNode, NodeKind, Process};

pub(super) enum Failure {
    Missing,
    Large,
}
type Output<T> = Result<T, Failure>;

pub(super) fn draw(
    out: &mut String,
    p: &Process,
    t: &'static crate::canvas_text::CanvasText,
) -> Output<()> {
    if let Some(frame) = p.local_pool() {
        let (x, y, w, h) = area(&frame)?;
        out.push_str(&format!(
            "<rect x='{x}' y='{y}' width='{w}' height='{h}' fill='none' stroke='#203e5a'/>"
        ));
        if let Some(name) = p.participant().and_then(|p| p.name.as_deref()) {
            let width = w.min(240.);
            label(out, name, (x + width / 2., y - 14.), (width, 24.))?;
        }
    }
    lanes(out, p)?;
    for item in p.visible_artifacts() {
        artifact(out, p, item)?;
    }
    routes(out, p, false)?;
    for link in p.visible_data_links() {
        out.push_str("<polyline stroke-dasharray='1.6 4' marker-end='url(#open)' points='");
        points(out, &link.layout)?;
    }
    for d in p.data_shapes() {
        data_shape(out, p, d)?;
    }
    let starts = crate::projection::EventStarts::new(p);
    let insets = crate::projection::TaskInsets::new(p);
    let gates = crate::projection::GatewayLabels::new(p);
    for node in crate::projection::paint_order(p) {
        shape(
            out,
            node,
            (insets.for_node(node), gates.offset(node.id(), 130.)),
            crate::projection::start_marker(&starts, node),
        )?;
    }
    routes(out, p, true)?;
    for flow in p.visible_flows() {
        if let Some((name, x, y)) = caption(flow, None, t) {
            out.push_str("<g class='route'>");
            if let Some(b) = flow.label_bounds() {
                positioned(out, name, b)?;
            } else {
                label(out, name, (x, y), (180., 48.))?;
            }
            out.push_str("</g>");
        }
    }
    Ok(())
}

fn lanes(out: &mut String, p: &Process) -> Output<()> {
    for (lane, head, outer) in lane_headers(p) {
        let (x, y, w, h) = area(lane.bounds())?;
        let class = if outer { "parent-lane" } else { "lane" };
        out.push_str(&format!("<g class='{class}'><rect x='{x}' y='{y}' width='{w}' height='{h}'/><rect x='{x}' y='{y}' width='{head}' height='{h}' fill='#eaf1f8'/>"));
        label(out, lane.name(), (x + head / 2., y + h / 2.), (head, h))?;
        out.push_str("</g>");
    }
    Ok(())
}

fn data_shape(out: &mut String, p: &Process, d: &flow_domain::DataItem) -> Output<()> {
    let flow_domain::DataItem::Reference { target, bounds, .. } = d else {
        return Ok(());
    };
    let (x, y, w, h) = area(bounds)?;
    out.push_str("<path class='node' stroke-linejoin='round' d='");
    for line in crate::projection::data_mark(p, target) {
        out.push('M');
        for (a, b) in line {
            let u = x + w * f64::from(*a) / 100.;
            let v = y + h * f64::from(*b) / 100.;
            out.push_str(&format!("{u},{v} "));
        }
    }
    out.push_str("'/>");
    if out.len() > LIMIT {
        return Err(Failure::Large);
    }
    if let Some(title) = crate::projection::data_caption(p, d) {
        if let Some(frame) = d.label().and_then(flow_domain::Label::bounds) {
            positioned(out, &title, frame)?;
        } else if crate::projection::data_state_name(d).is_some() {
            label(out, &title, (x + w / 2., y + h + 24.), (160., 46.))?;
        } else {
            label(out, &title, (x + w / 2., y + h + 16.), (130., 30.))?;
        }
    }
    Ok(())
}

fn artifact(out: &mut String, p: &Process, item: &flow_domain::Artifact) -> Output<()> {
    use flow_domain::Artifact;
    match item {
        Artifact::Group { bounds, value, .. } => {
            let (x, y, w, h) = area(bounds)?;
            out.push_str(&format!("<rect x='{x}' y='{y}' width='{w}' height='{h}' rx='9' stroke='#25415b' stroke-width='1.6' stroke-dasharray='11 4 2 4' fill='none'/>"));
            if let Some(name) = value.as_ref().and_then(|id| p.category_value(id)) {
                if let Some(b) = item.label().and_then(flow_domain::Label::bounds) {
                    positioned(out, name, b)?;
                } else {
                    label(out, name, (x + w / 2., y + 14.), (w, 26.))?;
                }
            }
        }
        Artifact::Association { layout, .. } => {
            out.push_str("<polyline stroke-dasharray='2 4' points='");
            points(out, layout)?;
        }
        Artifact::Annotation { bounds, text, .. } => {
            let (x, y, w, h) = area(bounds)?;
            let end = x + w.min(10.);
            out.push_str(&format!("<path d='M{end} {y}H{x}v{h}H{end}' stroke='#25415b' stroke-width='1.9' fill='none'/>"));
            if let Some(body) = text {
                let width = (w - 10.).max(1.);
                label(out, body, (x + w - width / 2., y + h / 2.), (width, h))?;
            }
        }
    }
    Ok(())
}

fn routes(out: &mut String, p: &Process, message: bool) -> Output<()> {
    for flow in p.visible_flows().filter(|f| f.is_message() == message) {
        if flow.is_message() {
            out.push_str("<polyline stroke-dasharray='9 6' marker-start='url(#circle)' marker-end='url(#open)' points='");
        } else {
            out.push_str("<polyline marker-end='url(#tip)' points='");
        }
        let layout = flow.layout().ok_or(Failure::Missing)?;
        points(out, layout)?;
        route_start(out, flow.into(), layout);
    }
    Ok(())
}

fn route_start(
    out: &mut String,
    kind: crate::route_kind::RouteKind,
    layout: &flow_domain::EdgeLayout,
) {
    let mut vertices = kind.vertices(layout.points().iter().map(|p| (p.x(), p.y())));
    let Some((x, y)) = vertices.next() else {
        return;
    };
    out.push_str(&format!("<path d='M{x} {y}"));
    for (u, v) in vertices {
        out.push_str(&format!("L{u} {v}"));
    }
    if kind == crate::route_kind::RouteKind::Conditional {
        out.push_str("Z' fill='white' stroke='#25415b' stroke-width='1.6'/>");
    } else {
        out.push_str("' fill='none' stroke='#25415b' stroke-width='2'/>");
    }
}

fn points(out: &mut String, layout: &flow_domain::EdgeLayout) -> Output<()> {
    for point in layout.points() {
        let (x, y) = (point.x(), point.y());
        if out.len() > LIMIT || x.abs() > 1e6 || y.abs() > 1e6 {
            return Err(Failure::Large);
        }
        out.push_str(&format!("{x},{y} "));
    }
    out.push_str("'/>");
    Ok(())
}

fn area(b: &Bounds) -> Output<(f64, f64, f64, f64)> {
    let (x, y, w, h) = (b.origin().x(), b.origin().y(), b.width(), b.height());
    if x.abs().max(y.abs()).max(w).max(h) > 1e6 {
        return Err(Failure::Large);
    }
    Ok((x, y, w, h))
}

fn label(out: &mut String, text: &str, (x, y): (f64, f64), (w, h): (f64, f64)) -> Output<()> {
    if out.len() + text.len() > LIMIT {
        return Err(Failure::Large);
    }
    if !text.is_empty() {
        out.push_str(&format!(
            "<text x='{x}' y='{y}' data-w='{w}' data-h='{h}'>{}</text>",
            escape(text)
        ));
    }
    Ok(())
}

fn task_symbol(out: &mut String, kind: NodeKind, (x, y, size): (f64, f64, f64)) {
    if size == 0. {
        return;
    }
    let (left, top, scale) = (x + size / 4., y + size / 4., size / 20.);
    if kind.message_direction().is_some() {
        envelope(out, kind, (left + size / 2., top + size / 2., scale));
        return;
    }
    out.push_str(&format!("<path transform='translate({left} {top}) scale({scale})' fill='none' stroke-width='1.5' stroke-linejoin='round' d='"));
    for points in crate::projection::task_mark(kind) {
        out.push('M');
        for (a, b) in *points {
            out.push_str(&format!("{a} {b} "));
        }
    }
    out.push_str("'/>");
}

fn positioned(out: &mut String, name: &str, b: &Bounds) -> Output<()> {
    let (_, _, w, h) = area(b)?;
    label(out, name, b.center(), (w, h))
}

fn outside_label(out: &mut String, node: &FlowNode, at: (f64, f64)) -> Output<()> {
    let name = node.name().unwrap_or("");
    if let Some(b) = node.label_bounds() {
        positioned(out, name, b)
    } else {
        label(out, name, at, (130., 30.))
    }
}

fn event_mark(out: &mut String, kind: NodeKind, (cx, cy): (f64, f64), (w, h): (f64, f64)) {
    if let Some(points) = crate::projection::event_polygon(kind) {
        let scale = w.min(h) / 36.;
        let fill = if kind.is_throwing() {
            "#203e5a"
        } else {
            "none"
        };
        out.push_str(&format!("<polygon transform='translate({cx} {cy}) scale({scale})' fill='{fill}' stroke-width='1.3' points='"));
        for [x, y] in points {
            out.push_str(&format!("{x},{y} "));
        }
        out.push_str("'/>");
    }
    if kind.is_timer() || kind.is_conditional_event() {
        let scale = w.min(h) / 36.;
        let r = crate::projection::CLOCK_RADIUS;
        out.push_str(&format!(
            "<g transform='translate({cx} {cy}) scale({scale})' fill='none' stroke-width='1.3'>"
        ));
        let lines: &[[i32; 4]] = if kind.is_timer() {
            out.push_str(&format!("<circle r='{r}'/>"));
            &crate::projection::CLOCK_LINES
        } else {
            &crate::projection::CONDITION_LINES
        };
        out.push_str("<path d='");
        for [x, y, u, v] in lines {
            out.push_str(&format!("M{x} {y}L{u} {v}"));
        }
        out.push_str("'/></g>");
    }
    if kind == NodeKind::TerminateEnd {
        let radius = w.min(h) * crate::projection::TERMINATE_RADIUS;
        out.push_str(&format!(
            "<circle cx='{cx}' cy='{cy}' r='{radius}' fill='#203e5a' stroke='none'/>"
        ));
    }
    envelope(out, kind, (cx, cy, w.min(h) / 36.));
}

fn envelope(out: &mut String, kind: NodeKind, (cx, cy, scale): (f64, f64, f64)) {
    if let Some(direction) = kind.message_direction() {
        let (body, flap) = if direction == flow_domain::MessageDirection::Receive {
            ("white", "#203e5a")
        } else {
            ("#203e5a", "white")
        };
        out.push_str(&format!("<g transform='translate({cx} {cy}) scale({scale})' stroke-width='1.2'><rect x='-9' y='-6' width='18' height='12' fill='{body}'/><path d='M-9 -6L0 1L9 -6' fill='none' stroke='{flap}'/></g>"));
    }
}

fn event_shape(out: &mut String, node: &FlowNode, (cx, cy): (f64, f64), (w, h): (f64, f64)) {
    let (rx, ry) = (w / 2., h / 2.);
    let dash = if node.non_interrupting() {
        " stroke-dasharray='5 3'"
    } else {
        ""
    };
    let weight = if node.kind().is_end() { 4 } else { 2 };
    out.push_str(&format!(
        "<ellipse cx='{cx}' cy='{cy}' rx='{rx}' ry='{ry}' stroke-width='{weight}'{dash}/>"
    ));
    if matches!(
        node.kind(),
        NodeKind::Boundary(_) | NodeKind::Intermediate(_)
    ) {
        out.push_str(&format!(
            "<ellipse cx='{cx}' cy='{cy}' rx='{}' ry='{}' stroke-width='1.2'{dash}/>",
            w * 0.4,
            h * 0.4
        ));
    }
    event_mark(out, node.kind(), (cx, cy), (w, h));
}

fn task_shape(
    out: &mut String,
    node: &FlowNode,
    (x, y, w, h): (f64, f64, f64, f64),
    insets: [f64; 4],
) -> Output<()> {
    let name = node.name().unwrap_or("");
    out.push_str(&format!(
        "<rect x='{x}' y='{y}' width='{w}' height='{h}' rx='3'/>"
    ));
    let size = crate::projection::task_mark_size(node.kind(), w, h);
    task_symbol(out, node.kind(), (x, y, size));
    let inset = size * 1.25;
    let bottom = loop_layout(node, w, h).map_or(0., |l| l.height());
    let [u, v, tw, th] = crate::projection::task_text_rect(insets, (w, h), (inset, bottom));
    if tw > 0. && th > 0. {
        label(out, name, (x + u + tw / 2., y + v + th / 2.), (tw, th))?;
    }
    Ok(())
}

fn gateway_shape(
    out: &mut String,
    node: &FlowNode,
    (x, y, w, h): (f64, f64, f64, f64),
    (cx, cy): (f64, f64),
) {
    out.push_str(&format!(
        "<path d='M{cx} {y}L{} {cy}L{cx} {}L{x} {cy}Z",
        x + w,
        y + h
    ));
    let unit = w.min(h) / 14.;
    let kind = node.kind();
    for &[a, b, c, d] in crate::projection::gateway_mark(kind, node.marker_visible()) {
        out.push_str(&format!(
            " M{} {}L{} {}",
            cx + unit * f64::from(a),
            cy + unit * f64::from(b),
            cx + unit * f64::from(c),
            cy + unit * f64::from(d)
        ));
    }
    out.push_str("'/>");
    if kind == NodeKind::Inclusive {
        let radius = w.min(h) * crate::projection::INCLUSIVE_RADIUS;
        out.push_str(&format!(
            "<circle cx='{cx}' cy='{cy}' r='{radius}' fill='none' stroke-width='2.5'/>"
        ));
    }
    if kind == NodeKind::EventBased {
        let scale = w.min(h) / 50.;
        out.push_str(&format!(
            "<g transform='translate({cx} {cy}) scale({scale})' fill='none' stroke-width='1.5'>"
        ));
        for r in crate::projection::WAIT_RINGS {
            out.push_str(&format!("<circle r='{r}'/>"));
        }
        out.push_str("<polygon points='");
        for [x, y] in crate::projection::WAIT_MARK {
            out.push_str(&format!("{x},{y} "));
        }
        out.push_str("'/></g>");
    }
}

fn loop_layout(node: &FlowNode, w: f64, h: f64) -> Option<LoopLayout> {
    LoopLayout::new(
        node.activity_loop().map(|v| v.kind.marker()),
        node.collapsed(),
        w,
        h,
    )
}

fn repeat_mark(out: &mut String, layout: &LoopLayout, cx: f64, b: f64) {
    let scale = layout.scale;
    out.push_str(&format!("<g class='loop' transform='translate({} {}) scale({scale})' style='stroke-width:1.8;fill:none;stroke-linejoin:round;stroke-linecap:round'>",cx+layout.dx,b-13.*scale));
    for &[x, y, u, v] in layout.lines() {
        out.push_str(&format!("<path d='M{x} {y}L{u} {v}'/>"));
    }
    out.push_str("</g>");
}

fn subprocess_label(
    out: &mut String,
    node: &FlowNode,
    (x, y, w, h): (f64, f64, f64, f64),
    (layout, start): (Option<&LoopLayout>, Option<&FlowNode>),
) -> Output<()> {
    let dash = if node.event_subprocess() {
        " stroke-dasharray='1.6 4'"
    } else {
        ""
    };
    out.push_str(&format!(
        "<rect x='{x}' y='{y}' width='{w}' height='{h}' rx='7' fill='none'{dash}/>"
    ));
    let (cx, cy) = (x + w / 2., y + h / 2.);
    let name = node.name().unwrap_or("");
    if node.collapsed() {
        let (dx, scale) = layout.map_or((0., 1.), |l| (l.dx, l.scale));
        out.push_str(&format!("<g transform='translate({} {}) scale({scale})'><rect x='-7' y='-7' width='14' height='14'/><path d='M-4 0H4M0 -4V4'/></g>",cx-dx,y+h-13.*scale));
        let bottom = layout.map_or(0., |l| l.height());
        let inset = if let Some(event) = start {
            let d = crate::projection::start_diameter(w, h);
            let offset = 4. + d / 2.;
            event_shape(out, event, (x + offset, y + offset), (d, d));
            d + 6.
        } else {
            0.
        };
        label(
            out,
            name,
            (cx + inset / 2., cy - bottom / 2.),
            ((w - inset).max(0.), h - bottom),
        )?;
    } else {
        label(out, name, (cx, y + 14.), (w, 28.))?;
    }
    Ok(())
}

fn node_group(out: &mut String, node: &FlowNode) {
    out.push_str(if node.kind().is_call() {
        "<g class='node' style='stroke-width:3.5'>"
    } else {
        "<g class='node'>"
    });
}

fn pool_shape(out: &mut String, node: &FlowNode, (x, y, w, h): (f64, f64, f64, f64)) -> Output<()> {
    use crate::projection::{POOL_HEIGHT, POOL_MARGIN, POOL_WIDTH};
    let (center, width, height, fill) = if node.internal_pool() {
        let width = f64::from(POOL_WIDTH);
        (
            x - f64::from(POOL_MARGIN) + width / 2.,
            width,
            f64::from(POOL_HEIGHT),
            " fill='none'",
        )
    } else {
        (x + w / 2., w, h, "")
    };
    out.push_str(&format!(
        "<rect x='{x}' y='{y}' width='{w}' height='{h}'{fill}/>"
    ));
    label(
        out,
        node.name().unwrap_or(""),
        (center, y + h / 2.),
        (width, height),
    )
}

fn shape(
    out: &mut String,
    node: &FlowNode,
    (insets, dx): ([f64; 4], f64),
    start: Option<&FlowNode>,
) -> Output<()> {
    let (x, y, w, h) = area(node.bounds().ok_or(Failure::Missing)?)?;
    let (rx, ry) = (w / 2., h / 2.);
    let (cx, cy) = (x + rx, y + ry);
    let layout = loop_layout(node, w, h);
    node_group(out, node);
    match node.kind() {
        NodeKind::CallActivity(flow_domain::CallKind::Process) | NodeKind::SubProcess => {
            subprocess_label(out, node, (x, y, w, h), (layout.as_ref(), start))?;
        }
        NodeKind::Pool => pool_shape(out, node, (x, y, w, h))?,
        NodeKind::CallActivity(
            flow_domain::CallKind::Unspecified
            | flow_domain::CallKind::Task
            | flow_domain::CallKind::UserTask,
        )
        | NodeKind::Task
        | NodeKind::UserTask
        | NodeKind::ServiceTask
        | NodeKind::ManualTask
        | NodeKind::BusinessRuleTask
        | NodeKind::ScriptTask
        | NodeKind::SendTask
        | NodeKind::ReceiveTask => {
            task_shape(out, node, (x, y, w, h), insets)?;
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
        | NodeKind::End => {
            event_shape(out, node, (cx, cy), (w, h));
        }
        NodeKind::Inclusive | NodeKind::EventBased | NodeKind::Exclusive | NodeKind::Parallel => {
            gateway_shape(out, node, (x, y, w, h), (cx, cy));
        }
    }
    if let Some(l) = layout {
        repeat_mark(out, &l, cx, y + h);
    }
    if node.kind().external_label() {
        outside_label(out, node, (cx + dx, y + h + 16.))?;
    }
    out.push_str("</g>");
    Ok(())
}
