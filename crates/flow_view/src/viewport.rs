use crate::tool::Tool;
use flow_domain::{Bounds, Process};

#[derive(Clone, Copy)]
pub(crate) struct Viewport {
    pub(crate) zoom: i32,
    pub(crate) grid: crate::Grid,
    origin: (f64, f64),
}

impl Viewport {
    pub(crate) fn initial() -> Self {
        Self {
            zoom: 100,
            grid: crate::Grid::INITIAL,
            origin: (144., 88.),
        }
    }
    pub(crate) fn scale(&self) -> f64 {
        f64::from(self.zoom) / 100.
    }
    pub(crate) fn screen(&self, x: f64, y: f64) -> (f32, f32) {
        (
            (self.origin.0 + x * self.scale()) as f32,
            (self.origin.1 + y * self.scale()) as f32,
        )
    }
    pub(crate) fn document(&self, point: (i32, i32)) -> (f64, f64) {
        (
            (f64::from(point.0) - self.origin.0) / self.scale(),
            (f64::from(point.1) - self.origin.1) / self.scale(),
        )
    }
    pub(crate) fn reset(&mut self) {
        *self = Self {
            grid: self.grid,
            ..Self::initial()
        };
    }
    pub(crate) fn grid_step(&self) -> f64 {
        let mut step = f64::from(self.grid.spacing());
        while step * self.scale() < 12. {
            step *= 2.;
        }
        step
    }
    pub(crate) fn grid_point(&self, (x, y): (f64, f64)) -> (f64, f64) {
        let step = self.grid_step();
        ((x / step).round() * step, (y / step).round() * step)
    }
    pub(crate) fn grid_dots(
        &self,
        [x, y, w, h]: [i32; 4],
        snap: bool,
        mut draw: impl FnMut(i32, i32),
    ) {
        let step = if snap {
            self.grid_step() * self.scale()
        } else {
            f64::from(crate::Grid::INITIAL.spacing())
        };
        let axis = |start: i32, length: i32, origin: f64| {
            let first = (origin - f64::from(start)).rem_euclid(step);
            (0..=(f64::from(length) / step) as i32)
                .map(move |i| start + (first + f64::from(i) * step).round() as i32)
                .take_while(move |n| *n < start + length)
        };
        for i in axis(x, w, self.origin.0) {
            for j in axis(y, h, self.origin.1) {
                draw(i, j);
            }
        }
    }
    pub(crate) fn area(&self, b: &Bounds) -> ((f32, f32), (f32, f32)) {
        let (x, y) = (b.origin().x(), b.origin().y());
        (
            self.screen(x, y),
            self.screen(x + b.width(), y + b.height()),
        )
    }
    pub(crate) fn handles(&self, bounds: &Bounds) -> Option<[(f32, f32); 4]> {
        let ((x, y), (r, b)) = self.area(bounds);
        if (r - x).min(b - y) < 16. {
            return None;
        }
        let (cx, cy) = ((x + r) / 2., (y + b) / 2.);
        Some([(x, cy), (r, cy), (cx, y), (cx, b)])
    }
    pub(crate) fn lane_header(
        &self,
        lane: &flow_domain::Lane,
        width: f64,
    ) -> ((f32, f32), (f32, f32)) {
        let ((x, y), (r, b)) = self.area(lane.bounds());
        let size = (width * self.scale()) as f32;
        if lane.vertical() {
            ((x, y), (r, b.min(y + size)))
        } else {
            ((x, y), (r.min(x + size), b))
        }
    }
    pub(crate) fn pan(&mut self, delta: (i32, i32)) {
        self.origin.0 += f64::from(delta.0);
        self.origin.1 += f64::from(delta.1);
    }
    pub(crate) fn zoom_at(&mut self, delta: i32, at: (i32, i32)) {
        let (x, y) = self.document(at);
        self.zoom = (self.zoom + delta).clamp(10, 300);
        self.origin = (
            f64::from(at.0) - x * self.scale(),
            f64::from(at.1) - y * self.scale(),
        );
    }
    pub(crate) fn fit(&mut self, process: &Process, size: (i32, i32)) {
        let [x, y, w, h] = Tool::Canvas.bounds(size.0, size.1);
        let margin = if process.pools().any(flow_domain::FlowNode::internal_pool) {
            crate::projection::POOL_MARGIN
        } else {
            0
        };
        let (x, w) = (x + margin, w - margin);
        let mut left = f64::INFINITY;
        let mut top = f64::INFINITY;
        let mut right = f64::NEG_INFINITY;
        let mut bottom = f64::NEG_INFINITY;
        let local = process.local_pool();
        for b in process
            .visible_nodes()
            .flat_map(|n| n.bounds().into_iter().chain(n.label_bounds()))
            .chain(process.visible_flows().filter_map(|f| f.label_bounds()))
            .chain(process.visible_artifacts().filter_map(|a| a.bounds()))
            .chain(
                process
                    .visible_artifacts()
                    .filter_map(|a| a.label()?.bounds()),
            )
            .chain(process.data_shapes().flat_map(|d| {
                d.bounds()
                    .into_iter()
                    .chain(d.label().and_then(flow_domain::Label::bounds))
            }))
            .chain(process.lane_parent().map(|p| p.lane.bounds()))
            .chain(process.lanes().iter().map(|l| l.bounds()))
            .chain(local.as_ref())
        {
            left = left.min(b.origin().x());
            top = top.min(b.origin().y());
            right = right.max(b.origin().x() + b.width());
            bottom = bottom.max(b.origin().y() + b.height());
        }
        for point in process
            .visible_flows()
            .filter_map(|f| f.layout())
            .chain(process.visible_artifacts().filter_map(|a| a.layout()))
            .chain(process.visible_data_links().map(|link| &link.layout))
            .flat_map(|l| l.points())
        {
            left = left.min(point.x());
            top = top.min(point.y());
            right = right.max(point.x());
            bottom = bottom.max(point.y());
        }
        if !left.is_finite() {
            self.reset();
            return;
        }
        self.zoom = fit_zoom(process, (w, h), (right - left, bottom - top));
        self.origin = (
            f64::from(x + w / 2) - (right + left) * self.scale() / 2.,
            f64::from(y + h / 2) - (bottom + top) * self.scale() / 2.,
        );
    }
}

fn fit_zoom(process: &Process, (w, h): (i32, i32), (width, height): (f64, f64)) -> i32 {
    // 全体表示では、図の縮尺にかかわらず状態付きの見出し（最大112×38）を収める。
    let (pad_x, pad_y) = if process
        .data_shapes()
        .any(|d| crate::projection::data_state_name(d).is_some())
    {
        (120, 92)
    } else {
        (48, 60)
    };
    let scale = (f64::from(w - pad_x) / width).min(f64::from(h - pad_y) / height);
    ((scale * 100.) as i32).clamp(1, 150)
}

#[test]
fn data_state_labels_fit_at_both_canvas_edges() -> Result<(), flow_domain::DiagramRejection> {
    use flow_domain::{DataItem, DataState, DataTarget, DiagramRejection, ElementId};
    let item = |id: &str, x| -> Result<DataItem, DiagramRejection> {
        Ok(DataItem::Reference {
            id: ElementId::parse(id).map_err(|_| DiagramRejection::UnknownNode)?,
            name: Some("申請書".into()),
            state: Some(DataState {
                id: None,
                name: Some("確認待ち".into()),
            }),
            target: DataTarget::Store(None),
            label: None,
            bounds: Bounds::new(x, 40., 40., 50.)?,
        })
    };
    let p = Process::new(None, None, alloc::vec![])
        .with_data(alloc::vec![item("a", 50.)?, item("b", 480.)?]);
    let mut view = Viewport::initial();
    view.fit(&p, (760, 600));
    let [x, _, w, _] = Tool::Canvas.bounds(760, 600);
    for point in [70., 500.] {
        let center = view.screen(point, 90.).0;
        assert!(center - 56. >= x as f32 && center + 56. <= (x + w) as f32);
    }
    Ok(())
}

#[test]
fn grid_points_match_visible_dots_across_pan_and_zoom() {
    for zoom in [1, 10, 24, 49, 50, 80, 100, 111, 150, 300] {
        let mut view = Viewport::initial();
        view.pan((153, 94));
        view.zoom_at(zoom - 100, (266, 133));
        view.zoom = zoom;
        let mut count = 0;
        view.grid_dots([125, 68, 620, 324], true, |x, y| {
            count += 1;
            let (a, b) = view.grid_point(view.document((x, y)));
            let (u, v) = view.screen(a, b);
            assert!((u - x as f32).abs() <= 0.501 && (v - y as f32).abs() <= 0.501);
        });
        assert!(count > 0 && count <= 52 * 27);
        assert!(view.grid_step() * view.scale() >= 12.);
    }
}
#[test]
fn grid_rounds_both_sides_of_the_document_origin() {
    let mut view = Viewport::initial();
    assert_eq!(view.grid_point((-13., 11.)), (-24., 0.));
    view.zoom_at(-60, (150, 320));
    assert_eq!(view.grid_point((-25., 20.)), (-48., 0.));
    view.zoom_at(110, (480, 151));
    assert_eq!(view.grid_point((-13., 11.)), (-24., 0.));
}
