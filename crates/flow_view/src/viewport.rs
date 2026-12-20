use crate::tool::Tool;
use flow_domain::{Bounds, Process};

#[derive(Clone, Copy)]
pub(crate) struct Viewport {
    pub(crate) zoom: i32,
    origin: (f64, f64),
}

impl Viewport {
    pub(crate) fn initial() -> Self {
        Self {
            zoom: 100,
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
    pub(crate) fn lane_header(&self, lane: &flow_domain::Lane) -> ((f32, f32), (f32, f32)) {
        let ((x, y), (r, b)) = self.area(lane.bounds());
        (
            (x, y),
            (
                r.min(x + (crate::projection::LANE_HEADER * self.scale()) as f32),
                b,
            ),
        )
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
        let mut left = f64::INFINITY;
        let mut top = f64::INFINITY;
        let mut right = f64::NEG_INFINITY;
        let mut bottom = f64::NEG_INFINITY;
        for b in process
            .nodes()
            .iter()
            .filter_map(|n| n.bounds())
            .chain(process.lanes().iter().map(|l| l.bounds()))
        {
            left = left.min(b.origin().x());
            top = top.min(b.origin().y());
            right = right.max(b.origin().x() + b.width());
            bottom = bottom.max(b.origin().y() + b.height());
        }
        for point in process
            .flows()
            .iter()
            .filter_map(|f| f.layout())
            .flat_map(|l| l.points())
        {
            left = left.min(point.x());
            top = top.min(point.y());
            right = right.max(point.x());
            bottom = bottom.max(point.y());
        }
        if !left.is_finite() {
            *self = Self::initial();
            return;
        }
        self.zoom = ((f64::from(w - 48) / (right - left)).min(f64::from(h - 60) / (bottom - top))
            * 100.) as i32;
        self.zoom = self.zoom.clamp(1, 150);
        self.origin = (
            f64::from(x + w / 2) - (right + left) * self.scale() / 2.,
            f64::from(y + h / 2) - (bottom + top) * self.scale() / 2.,
        );
    }
}
