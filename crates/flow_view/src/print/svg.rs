use super::{LIMIT, escape};
use crate::projection::{LANE_HEADER, caption};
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
    for lane in p.lanes() {
        let (x, y, w, h) = area(lane.bounds())?;
        let head = LANE_HEADER.min(w);
        out.push_str(&format!("<g class='lane'><rect x='{x}' y='{y}' width='{w}' height='{h}'/><rect x='{x}' y='{y}' width='{head}' height='{h}' fill='#eaf1f8'/>"));
        label(out, lane.name(), (x + head / 2., y + h / 2.), (head, h))?;
        out.push_str("</g>");
    }
    for flow in p.flows() {
        out.push_str("<polyline marker-end='url(#tip)' points='");
        for point in flow.layout().ok_or(Failure::Missing)?.points() {
            let (x, y) = (point.x(), point.y());
            if out.len() > LIMIT || x.abs() > 1e6 || y.abs() > 1e6 {
                return Err(Failure::Large);
            }
            out.push_str(&format!("{x},{y} "));
        }
        out.push_str("'/>");
    }
    for node in p.nodes() {
        shape(out, node)?;
    }
    for flow in p.flows() {
        if let Some((name, x, y)) = caption(flow, None, t) {
            out.push_str("<g class='route'>");
            label(out, name, (x, y), (180., 48.))?;
            out.push_str("</g>");
        }
    }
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

fn shape(out: &mut String, node: &FlowNode) -> Output<()> {
    let (x, y, w, h) = area(node.bounds().ok_or(Failure::Missing)?)?;
    let (rx, ry) = (w / 2., h / 2.);
    let (cx, cy) = (x + rx, y + ry);
    let name = node.name().unwrap_or("");
    out.push_str("<g class='node'>");
    match node.kind() {
        NodeKind::Task => {
            out.push_str(&format!(
                "<rect x='{x}' y='{y}' width='{w}' height='{h}' rx='3'/>"
            ));
            label(out, name, (cx, cy), (w, h))?;
        }
        NodeKind::Start | NodeKind::End => {
            let weight = if node.kind() == NodeKind::End { 4 } else { 2 };
            out.push_str(&format!(
                "<ellipse cx='{cx}' cy='{cy}' rx='{rx}' ry='{ry}' stroke-width='{weight}'/>"
            ));
        }
        NodeKind::Exclusive | NodeKind::Parallel => {
            out.push_str(&format!(
                "<path d='M{cx} {y}L{} {cy}L{cx} {}L{x} {cy}Z",
                x + w,
                y + h
            ));
            let unit = w.min(h) / 14.;
            for &[a, b, c, d] in crate::projection::gateway_mark(node.kind()) {
                out.push_str(&format!(
                    " M{} {}L{} {}",
                    cx + unit * f64::from(a),
                    cy + unit * f64::from(b),
                    cx + unit * f64::from(c),
                    cy + unit * f64::from(d)
                ));
            }
            out.push_str("'/>");
        }
    }
    if node.kind() != NodeKind::Task {
        label(out, name, (cx, y + h + 16.), (130., 30.))?;
    }
    out.push_str("</g>");
    Ok(())
}
