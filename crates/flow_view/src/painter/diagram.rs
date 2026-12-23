mod badge_space;
mod task;

use super::{Painter, rect};
use crate::controls::Controls;
use crate::{diagrams::Diagrams, glyph::Glyph};
use flow_domain::NodeKind;
use mltg::{DrawCommand, Rect, Result};

fn projection(
    center: (i32, i32),
    [x, y, r, b]: [f64; 4],
    scale: f64,
) -> impl Fn([f64; 2]) -> (f32, f32) + Copy {
    move |[a, d]: [f64; 2]| {
        (
            (center.0 as f64 + (a - (x + r) * 0.5) * scale) as f32,
            (center.1 as f64 + (d - (y + b) * 0.5) * scale) as f32,
        )
    }
}

fn diagram_margin(data: &Diagrams) -> i32 {
    if data
        .sides
        .iter()
        .flatten()
        .any(|g| matches!(g, Glyph::Node(symbol, ..) if symbol.internal_pool))
    {
        168
    } else {
        72
    }
}

fn badge_width(label: &str) -> f32 {
    14. + label.chars().count() as f32 * 10.
}

fn badge_origin(
    internal: bool,
    ((x, y), (r, b)): ((f32, f32), (f32, f32)),
    label: &str,
) -> (f32, f32) {
    if internal {
        (r + 6. + badge_width(label) * 0.5, (y + b) * 0.5 + 17.)
    } else {
        (x, y)
    }
}

#[test]
fn pool_badge_stays_outside_content_and_heading() {
    let area = ((124., 190.), (216., 214.));
    for label in ["2", "12–14"] {
        let (x, y) = badge_origin(true, area, label);
        assert!(x - 7. - 5. * label.chars().count() as f32 >= 222.);
        assert!(y - 27. >= 190. && y - 7. <= 214.);
        assert_eq!(badge_origin(false, area, label), area.0);
    }
}

impl Painter {
    fn comparison_side(&mut self, cmd: &DrawCommand, i: usize, start: i32) -> Result<mltg::Brush> {
        let at = (start + 12, Controls::TOOL_BOTTOM + 4);
        if i == 0 {
            self.text(cmd, at, ("旧版", |p| &p.accent))?;
            Ok(self.accent.clone())
        } else {
            self.text(cmd, at, ("新版", |p| &p.mint))?;
            Ok(self.mint.clone())
        }
    }

    pub(super) fn diagrams(
        &mut self,
        cmd: &DrawCommand,
        data: &Diagrams,
        state: &crate::controls::Controls,
    ) -> Result<()> {
        let (w, h, mode) = (
            state.width,
            state.diagram_height(),
            usize::from(state.hidden),
        );
        let top = Controls::TOOL_BOTTOM;
        if data.limited {
            return self.text(
                cmd,
                (12, top + 16),
                ("図の表示上限を超えたため変更表のみ表示します", |p| &p.muted),
            );
        }
        let [x, y, r, b] = data.bounds;
        let scale = ((w / 2 - diagram_margin(data)).max(1) as f64 / (r - x).max(1.))
            .min((h - 66) as f64 / (b - y).max(1.));
        for (i, side) in data.sides.iter().enumerate() {
            let start = i as i32 * w / 2;
            let center = (start + w / 4, top + h / 2 + 12);
            let map = projection(center, data.bounds, scale);
            let bounds = rect([start + 2, top, w / 2 - 4, h - 2]);
            cmd.fill(&bounds, &self.paper);
            cmd.push_clip(bounds);
            let ink = self.comparison_side(cmd, i, start)?;
            if side.is_empty() {
                self.text(cmd, (center.0 - 38, center.1), ("図形なし", |p| &p.muted))?;
            }
            let mut starts = alloc::vec::Vec::new();
            for glyph in side {
                let mark = glyph.mark(mode);
                let brush = self.highlight(mark, state, &ink);
                match glyph {
                    Glyph::Route(points, kind, _numbers) => {
                        self.route(cmd, (points, mark.label(), *kind), (&brush, map))?;
                        if *kind == crate::route_kind::RouteKind::Message
                            && let Some(p) = points.first()
                        {
                            starts.push((map(*p), brush));
                        }
                    }
                    Glyph::Node(kind, a, b, name, ..) => {
                        let area = (map(*a), map(*b));
                        self.node(cmd, area, (*kind, name, &self.muted))?;
                    }
                }
            }
            for (point, brush) in starts {
                self.message_start(cmd, point, &brush);
            }
            self.change_badges(
                (cmd, &ink),
                (side, mode, state),
                (map, [start + 5, top + 4, w / 2 - 10, h - 10]),
            )?;
            cmd.pop_clip();
        }
        cmd.fill(&rect([w / 2 - 1, top, 2, h]), &self.panel);
        Ok(())
    }

    fn highlight(
        &self,
        mark: &crate::mark::Mark,
        state: &crate::controls::Controls,
        ink: &mltg::Brush,
    ) -> mltg::Brush {
        if mark.includes(state.selection.number()) {
            ink.clone()
        } else {
            self.muted.clone()
        }
    }

    fn route(
        &mut self,
        cmd: &DrawCommand,
        (points, mark, kind): (&[[f64; 2]], &str, crate::route_kind::RouteKind),
        (ink, map): (&mltg::Brush, impl Fn([f64; 2]) -> (f32, f32)),
    ) -> Result<()> {
        let brush = if mark.is_empty() { &self.muted } else { ink };
        for pair in points.windows(2) {
            cmd.stroke(
                &mltg::line(map(pair[0]), map(pair[1])),
                brush,
                2.,
                (kind == crate::route_kind::RouteKind::Message).then_some(&self.message_dash),
            );
        }
        for point in points.iter().skip(1).take(points.len().saturating_sub(2)) {
            let (a, d) = map(*point);
            cmd.fill(&Rect::new((a - 2.5, d - 2.5), (2_f32, 2_f32)), brush);
        }
        self.route_start(cmd, (kind, brush), points.iter().map(|p| map(*p)))?;
        if let [.., from, to] = points {
            arrow(cmd, brush, map(*from), map(*to));
        }
        Ok(())
    }
    pub(super) fn route_start(
        &self,
        cmd: &DrawCommand,
        (kind, brush): (crate::route_kind::RouteKind, &mltg::Brush),
        points: impl Iterator<Item = (f32, f32)>,
    ) -> Result<()> {
        let mut vertices = kind
            .vertices(points.map(|(x, y)| (f64::from(x), f64::from(y))))
            .map(|(x, y)| (x as f32, y as f32));
        let Some(first) = vertices.next() else {
            return Ok(());
        };
        if kind == crate::route_kind::RouteKind::Default {
            if let Some(last) = vertices.next() {
                cmd.stroke(&mltg::line(first, last), brush, 2., None);
            }
        } else {
            let mut figure = self.factory.create_filled_path()?.begin(first);
            for vertex in vertices {
                figure = figure.line_to(vertex);
            }
            let path = figure.end(mltg::FigureEnd::Closed)?.close()?;
            cmd.fill(&path, &self.paper);
            cmd.stroke(&path, brush, 1.6, None);
        }
        Ok(())
    }
    fn change_badges(
        &mut self,
        (cmd, ink): (&DrawCommand, &mltg::Brush),
        (side, mode, state): (&[Glyph], usize, &Controls),
        (map, frame): (impl Fn([f64; 2]) -> (f32, f32), [i32; 4]),
    ) -> Result<()> {
        if side
            .iter()
            .all(|g| g.mark(mode).label().is_empty() && g.start_mark(mode).is_none())
        {
            return Ok(());
        }
        let mut space = badge_space::BadgeSpace::new(frame);
        space.cover(
            (frame[0] as f32, frame[1] as f32),
            ((frame[0] + 44) as f32, (frame[1] + 20) as f32),
        );
        let mut items = alloc::vec::Vec::new();
        for glyph in side {
            let mark = glyph.mark(mode);
            let at = match glyph {
                Glyph::Node(kind, a, b, ..) => {
                    let area = (map(*a), map(*b));
                    space.node(kind, area);
                    if let Some(start) = glyph.start_mark(mode) {
                        let ((x, y), (r, b)) = area;
                        let d = crate::projection::start_diameter((r - x).into(), (b - y).into())
                            as f32;
                        items.push(((x + 4. + d * 0.5, y), start));
                        (r, y)
                    } else {
                        badge_origin(kind.internal_pool, area, mark.label())
                    }
                }
                Glyph::Route(points, kind, _) => {
                    space.marker(*kind, points.iter().map(|p| map(*p)));
                    for pair in points.windows(2) {
                        space.line(map(pair[0]), map(pair[1]));
                    }
                    let [first, second, ..] = points.as_slice() else {
                        continue;
                    };
                    let (x, y) = map(*first);
                    let (u, v) = map(*second);
                    ((x + u) / 2., (y + v) / 2.)
                }
            };
            if !mark.label().is_empty() {
                items.push((at, mark));
            }
        }
        let mut badges = alloc::vec::Vec::new();
        for (at, mark) in items {
            let pos = space.place(at, badge_width(mark.label()));
            let brush = self.highlight(mark, state, ink);
            if pos != (at.0, at.1 - 17.) {
                cmd.stroke(&mltg::line(at, pos), &brush, 1., None);
            }
            badges.push((pos, mark, brush));
        }
        // 空きのない極小図でも現在の変更番号は最後に描く。
        badges.sort_by_key(|(_, mark, _)| mark.includes(state.selection.number()));
        for (position, mark, brush) in badges {
            self.badge(cmd, position, (mark.label(), &brush))?;
        }
        Ok(())
    }

    fn badge(
        &mut self,
        cmd: &DrawCommand,
        (x, y): (f32, f32),
        (label, ink): (&str, &mltg::Brush),
    ) -> Result<()> {
        let width = badge_width(label);
        let left = x - width / 2.;
        let bounds = Rect::new((left, y - 10.), (width, 20_f32));
        let pill = mltg::rounded_rect(bounds, (5_f32, 5_f32));
        cmd.fill(&pill, ink);
        self.text(cmd, (left as i32 + 7, y as i32 - 10), (label, |p| &p.paper))
    }

    pub(super) fn message_start(&self, cmd: &DrawCommand, (x, y): (f32, f32), brush: &mltg::Brush) {
        let circle =
            mltg::rounded_rect(Rect::new((x - 4., y - 4.), (8_f32, 8_f32)), (4_f32, 4_f32));
        cmd.fill(&circle, &self.paper);
        cmd.stroke(&circle, brush, 1.6, None);
    }
    fn start_marker(
        &self,
        cmd: &DrawCommand,
        (x, y, w, h): (f32, f32, f32, f32),
        (start, brush): (Option<(NodeKind, bool)>, &mltg::Brush),
    ) -> Result<f32> {
        let Some((kind, non_interrupting)) = start else {
            return Ok(0.);
        };
        let d = crate::projection::start_diameter(w.into(), h.into()) as f32;
        let offset = 4. + d / 2.;
        let mut marker = crate::node_symbol::NodeSymbol::plain(kind);
        marker.non_interrupting = non_interrupting;
        self.event_mark(cmd, (x + offset, y + offset, d, d), (marker, brush))?;
        Ok(d + 6.)
    }

    fn expand_mark(cmd: &DrawCommand, (cx, cy, scale): (f32, f32, f32), brush: &mltg::Brush) {
        cmd.stroke(
            &Rect::new(
                (cx - 7. * scale, cy - 7. * scale),
                (14. * scale, 14. * scale),
            ),
            brush,
            1.5,
            None,
        );
        cmd.stroke(
            &mltg::line((cx - 4. * scale, cy), (cx + 4. * scale, cy)),
            brush,
            1.6,
            None,
        );
        cmd.stroke(
            &mltg::line((cx, cy - 4. * scale), (cx, cy + 4. * scale)),
            brush,
            1.6,
            None,
        );
    }

    fn subprocess(
        &self,
        cmd: &DrawCommand,
        ((x, y), (r, b)): ((f32, f32), (f32, f32)),
        (symbol, name, brush): (crate::node_symbol::NodeSymbol, &str, &mltg::Brush),
    ) -> Result<()> {
        let area = Rect::from_points((x, y), (r, b));
        let collapsed = symbol.collapsed;
        let weight = if symbol.kind.is_call() { 3.5 } else { 1.6 };
        cmd.stroke(
            &mltg::rounded_rect(area, (7_f32, 7_f32)),
            brush,
            weight,
            symbol.event_subprocess.then_some(&self.association_dash),
        );
        if r - x < 20. || b - y < 18. {
            return Ok(());
        }
        let inset = self.start_marker(cmd, (x, y, r - x, b - y), (symbol.start, brush))?;
        cmd.push_clip(area);
        let cx = (x + r) * 0.5;
        let layout = crate::projection::LoopLayout::new(
            symbol.repeat,
            collapsed,
            (r - x).into(),
            (b - y).into(),
        );
        let scale = layout.as_ref().map_or(1., |l| l.scale as f32);
        let h = if collapsed {
            b - y - 22. * scale
        } else {
            (b - y).min(symbol.heading_height)
        };
        if h >= 14. {
            let text = self.task_layout(name, r - x - inset, h)?;
            cmd.fill(
                &text.position((cx + (inset - text.size().width) / 2., y)),
                &self.ink,
            );
        }
        if collapsed {
            let cx = cx - layout.as_ref().map_or(0., |l| l.dx as f32);
            let cy = b - 13. * scale;
            Self::expand_mark(cmd, (cx, cy, scale), brush);
        }
        cmd.pop_clip();
        Ok(())
    }
    fn repeat_mark(
        cmd: &DrawCommand,
        (cx, b, w, h): (f32, f32, f32, f32),
        (symbol, brush): (crate::node_symbol::NodeSymbol, &mltg::Brush),
    ) {
        let Some(layout) =
            crate::projection::LoopLayout::new(symbol.repeat, symbol.collapsed, w.into(), h.into())
        else {
            return;
        };
        let scale = layout.scale as f32;
        let cx = cx + layout.dx as f32;
        let cy = b - 13. * scale;
        let point = |x: i32, y: i32| (cx + x as f32 * scale, cy + y as f32 * scale);
        for &[x, y, u, v] in layout.lines() {
            cmd.stroke(
                &mltg::line(point(x, y), point(u, v)),
                brush,
                (1.8 * scale).max(1.1),
                None,
            );
        }
    }

    fn event_lines(
        cmd: &DrawCommand,
        (cx, cy, u): (f32, f32, f32),
        color: &mltg::Brush,
        kind: NodeKind,
    ) {
        let lines: &[[i32; 4]] = if kind.is_timer() {
            let r = crate::projection::CLOCK_RADIUS as f32 * u;
            let area = Rect::from_points((cx - r, cy - r), (cx + r, cy + r));
            cmd.stroke(&mltg::rounded_rect(area, (r, r)), color, 1.2, None);
            &crate::projection::CLOCK_LINES
        } else if kind.is_conditional_event() {
            &crate::projection::CONDITION_LINES
        } else {
            return;
        };
        let at = |x: i32, y: i32| (cx + x as f32 * u, cy + y as f32 * u);
        for &[x, y, a, b] in lines {
            cmd.stroke(
                &mltg::line(at(x, y), at(a, b)),
                color,
                u.clamp(0.7, 2.),
                None,
            );
        }
    }

    fn event_polygon(
        &self,
        cmd: &DrawCommand,
        (points, (cx, cy, u)): (&[[i32; 2]], (f32, f32, f32)),
        (color, filled): (&mltg::Brush, bool),
    ) -> Result<()> {
        let point = |[a, b]: [i32; 2]| (cx + u * a as f32, cy + u * b as f32);
        let mut figure = self.factory.create_filled_path()?.begin(point(points[0]));
        for &vertex in &points[1..] {
            figure = figure.line_to(point(vertex));
        }
        let path = figure.end(mltg::FigureEnd::Closed)?.close()?;
        if filled {
            cmd.fill(&path, color);
        }
        cmd.stroke(&path, color, 1.3, None);
        Ok(())
    }

    pub(super) fn event_mark(
        &self,
        cmd: &DrawCommand,
        (cx, cy, w, h): (f32, f32, f32, f32),
        (symbol, color): (crate::node_symbol::NodeSymbol, &mltg::Brush),
    ) -> Result<()> {
        let kind = symbol.kind;
        let outer = Rect::from_points((cx - w * 0.5, cy - h * 0.5), (cx + w * 0.5, cy + h * 0.5));
        let shape = mltg::rounded_rect(outer, (w / 2., h / 2.));
        if matches!(kind, NodeKind::Boundary(_)) {
            cmd.fill(&shape, &self.paper);
        }
        let dash = symbol.non_interrupting.then_some(&self.message_dash);
        cmd.stroke(&shape, color, if kind.is_end() { 3. } else { 1.5 }, dash);
        if matches!(kind, NodeKind::Boundary(_) | NodeKind::Intermediate(_)) {
            let inner =
                Rect::from_points((cx - w * 0.4, cy - h * 0.4), (cx + w * 0.4, cy + h * 0.4));
            cmd.stroke(
                &mltg::rounded_rect(inner, (w * 0.4, h * 0.4)),
                color,
                1.2,
                dash,
            );
        }
        if let Some(points) = crate::projection::event_polygon(kind) {
            self.event_polygon(
                cmd,
                (points, (cx, cy, w.min(h) / 36.)),
                (color, kind.is_throwing()),
            )?;
        }
        Self::event_lines(cmd, (cx, cy, w.min(h) / 36.), color, kind);
        if kind == NodeKind::TerminateEnd {
            let radius = w.min(h) * crate::projection::TERMINATE_RADIUS as f32;
            let area = Rect::from_points((cx - radius, cy - radius), (cx + radius, cy + radius));
            cmd.fill(&mltg::rounded_rect(area, (radius, radius)), color);
        }
        self.envelope(cmd, (cx, cy, w.min(h) / 36.), (kind, color));
        Ok(())
    }

    fn envelope(
        &self,
        cmd: &DrawCommand,
        (cx, cy, u): (f32, f32, f32),
        (kind, color): (NodeKind, &mltg::Brush),
    ) {
        let Some(direction) = kind.message_direction() else {
            return;
        };
        let left = (cx - 9. * u, cy - 6. * u);
        let right = (cx + 9. * u, cy - 6. * u);
        let envelope = Rect::from_points(left, (right.0, cy + 6. * u));
        let (body, flap) = if direction == flow_domain::MessageDirection::Receive {
            (&self.paper, color)
        } else {
            (color, &self.paper)
        };
        cmd.fill(&envelope, body);
        for start in [left, right] {
            cmd.stroke(&mltg::line(start, (cx, cy + u)), flap, 1.2, None);
        }
        cmd.stroke(&envelope, color, 1.2, None);
    }

    fn wait_mark(cmd: &DrawCommand, (cx, cy, unit): (f32, f32, f32), color: &mltg::Brush) {
        let stroke = (1.5 * unit).clamp(0.65, 2.);
        for radius in crate::projection::WAIT_RINGS {
            let r = unit * radius as f32;
            let area = Rect::from_points((cx - r, cy - r), (cx + r, cy + r));
            cmd.stroke(&mltg::rounded_rect(area, (r, r)), color, stroke, None);
        }
        let point = |[x, y]: [i32; 2]| (cx + unit * x as f32, cy + unit * y as f32);
        for pair in crate::projection::WAIT_MARK.windows(2) {
            cmd.stroke(
                &mltg::line(point(pair[0]), point(pair[1])),
                color,
                stroke,
                None,
            );
        }
    }
    fn gateway(
        cmd: &DrawCommand,
        ((x, y), (r, b)): ((f32, f32), (f32, f32)),
        (symbol, stroke_color): (crate::node_symbol::NodeSymbol, &mltg::Brush),
    ) {
        let (cx, cy) = ((r + x) / 2., (b + y) / 2.);
        let unit_size = (r - x).min(b - y);
        for (a, b) in [
            ((cx, y), (r, cy)),
            ((r, cy), (cx, b)),
            ((cx, b), (x, cy)),
            ((x, cy), (cx, y)),
        ] {
            cmd.stroke(&mltg::line(a, b), stroke_color, 1.6, None);
        }
        let kind = symbol.kind;
        if kind == NodeKind::Inclusive {
            let radius = unit_size * crate::projection::INCLUSIVE_RADIUS as f32;
            let area = Rect::from_points((cx - radius, cy - radius), (cx + radius, cy + radius));
            cmd.stroke(
                &mltg::rounded_rect(area, (radius, radius)),
                stroke_color,
                2.5,
                None,
            );
        }
        if kind == NodeKind::EventBased {
            Self::wait_mark(cmd, (cx, cy, unit_size / 50.), stroke_color);
        }
        let unit = unit_size / 14.;
        let point = |a: i32, b: i32| (cx + unit * a as f32, cy + unit * b as f32);
        for &[a, b, c, d] in crate::projection::gateway_mark(kind, symbol.marker_visible) {
            cmd.stroke(
                &mltg::line(point(a, b), point(c, d)),
                stroke_color,
                1.6,
                None,
            );
        }
    }
    fn pool(
        &self,
        cmd: &DrawCommand,
        ((x, y), (r, b)): ((f32, f32), (f32, f32)),
        (internal, name, stroke_color): (bool, &str, &mltg::Brush),
    ) -> Result<()> {
        let area = Rect::from_points((x, y), (r, b));
        let (w, h) = (r - x, b - y);
        let cx = (r + x) / 2.;
        if internal {
            use crate::projection::{POOL_HEIGHT, POOL_WIDTH, pool_heading};
            let size = (POOL_WIDTH as f32, POOL_HEIGHT as f32);
            cmd.stroke(&area, stroke_color, 1.6, None);
            if !name.is_empty() && h >= size.1 {
                let label = self.task_layout(name, size.0 + 4., size.1)?;
                let at = pool_heading(x, (y + b) * 0.5);
                cmd.push_clip(Rect::new(at, size));
                cmd.fill(&label.position(at), &self.ink);
                cmd.pop_clip();
            }
        } else {
            cmd.fill(&area, &self.panel);
            cmd.stroke(&area, stroke_color, 1.6, None);
            if w > 16. && h > 14. {
                let text = self.task_layout(name, w, h)?;
                cmd.push_clip(area);
                cmd.fill(&text.position((cx - text.size().width / 2., y)), &self.ink);
                cmd.pop_clip();
            }
        }
        Ok(())
    }

    pub(super) fn node(
        &self,
        cmd: &DrawCommand,
        ((x, y), (r, b)): ((f32, f32), (f32, f32)),
        (symbol, name, stroke_color): (crate::node_symbol::NodeSymbol, &str, &mltg::Brush),
    ) -> Result<()> {
        let kind = symbol.kind;
        let w = r - x;
        let h = b - y;
        let (cx, cy) = ((r + x) / 2., (b + y) / 2.);
        match kind {
            NodeKind::CallActivity(flow_domain::CallKind::Process) | NodeKind::SubProcess => {
                self.subprocess(cmd, ((x, y), (r, b)), (symbol, name, stroke_color))?
            }
            NodeKind::Pool => self.pool(
                cmd,
                ((x, y), (r, b)),
                (symbol.internal_pool, name, stroke_color),
            )?,
            NodeKind::CallActivity(
                flow_domain::CallKind::Task
                | flow_domain::CallKind::UserTask
                | flow_domain::CallKind::Unspecified,
            )
            | NodeKind::Task
            | NodeKind::UserTask
            | NodeKind::ServiceTask
            | NodeKind::ManualTask
            | NodeKind::BusinessRuleTask
            | NodeKind::ScriptTask
            | NodeKind::SendTask
            | NodeKind::ReceiveTask => {
                self.draw_task(cmd, ((x, y), (r, b)), (symbol, name, stroke_color))?;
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
                self.event_mark(cmd, (cx, cy, w, h), (symbol, stroke_color))?;
            }
            NodeKind::Inclusive
            | NodeKind::EventBased
            | NodeKind::Exclusive
            | NodeKind::Parallel => {
                Self::gateway(cmd, ((x, y), (r, b)), (symbol, stroke_color));
            }
        }
        Self::repeat_mark(cmd, (cx, b, w, h), (symbol, stroke_color));
        Ok(())
    }
}

pub(super) fn arrow(
    cmd: &DrawCommand,
    brush: &mltg::Brush,
    (a, b): (f32, f32),
    (x, y): (f32, f32),
) {
    let dx = x - a;
    let dy = y - b;
    let unit = dx.abs().max(dy.abs());
    if unit < 2. {
        return;
    }
    let k = 8_f32.min(unit * 0.6) / unit;
    for side in [-0.5, 0.5] {
        let tip = (x - k * (dx + side * dy), y - k * (dy - side * dx));
        cmd.stroke(&mltg::line(tip, (x, y)), brush, 2., None);
    }
}
