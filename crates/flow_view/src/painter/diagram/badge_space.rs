use alloc::{vec, vec::Vec};

/// 比較図の片側だけで使う。経路と番号を図面の縮尺によらず画面上で避ける。
pub(super) struct BadgeSpace {
    left: f32,
    top: f32,
    size: (f32, f32),
    step: f32,
    rows: Vec<Vec<bool>>,
}

impl BadgeSpace {
    pub(super) fn new([x, y, w, h]: [i32; 4]) -> Self {
        let (width, height) = (w.max(1) as f32, h.max(1) as f32);
        let step = (width.max(height) / 1024.).max(4.);
        Self {
            left: x as f32,
            top: y as f32,
            size: (width, height),
            step,
            rows: vec![vec![false; (width / step) as usize + 1]; (height / step) as usize + 1],
        }
    }

    fn cell(&self, (x, y): (f32, f32)) -> (usize, usize) {
        let col = ((x - self.left).clamp(0., self.size.0) / self.step) as usize;
        let row = ((y - self.top).clamp(0., self.size.1) / self.step) as usize;
        (col, row)
    }

    pub(super) fn cover(&mut self, a: (f32, f32), b: (f32, f32)) {
        let (l, t) = self.cell(a);
        let (r, d) = self.cell(b);
        for row in &mut self.rows[t.min(d)..=t.max(d)] {
            row[l.min(r)..=l.max(r)].fill(true);
        }
    }

    pub(super) fn node(
        &mut self,
        symbol: &crate::node_symbol::NodeSymbol,
        ((l, t), (r, b)): ((f32, f32), (f32, f32)),
    ) {
        if symbol.internal_pool || (symbol.kind.process_container() && !symbol.collapsed) {
            self.cover((l, t), (r, t));
            self.cover((l, b), (r, b));
            self.cover((l, t), (l, b));
            self.cover((r, t), (r, b));
            if symbol.internal_pool {
                use crate::projection::{POOL_HEIGHT, POOL_WIDTH, pool_heading};
                let (x, y) = pool_heading(l, (t + b) * 0.5);
                self.cover((x, y), (x + POOL_WIDTH as f32, y + POOL_HEIGHT as f32));
            } else {
                self.cover((l, t), (r, (t + symbol.heading_height).min(b)));
            }
        } else {
            self.cover((l, t), (r, b));
        }
    }

    pub(super) fn marker(
        &mut self,
        kind: crate::route_kind::RouteKind,
        points: impl Iterator<Item = (f32, f32)>,
    ) {
        for (x, y) in kind.vertices(points.map(|(x, y)| (f64::from(x), f64::from(y)))) {
            let (u, v) = (x as f32, y as f32);
            self.cover((u - 1., v - 1.), (u + 1., v + 1.));
        }
    }

    pub(super) fn line(&mut self, (x, y): (f32, f32), (r, b): (f32, f32)) {
        let span = (r - x).abs().max((b - y).abs());
        let n = (span / self.step).min(1024.) as usize + 1;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let (u, v) = (x + t * (r - x), y + t * (b - y));
            self.cover((u - 2., v - 2.), (u + 2., v + 2.));
        }
    }

    fn free(&self, (x, y): (f32, f32), half: f32) -> bool {
        let (l, t) = self.cell((x - half, y - 10.));
        let (r, d) = self.cell((x + half, y + 10.));
        self.rows[t..=d]
            .iter()
            .all(|row| !row[l..=r].contains(&true))
    }

    pub(super) fn place(&mut self, (x, y): (f32, f32), width: f32) -> (f32, f32) {
        let half = width / 2.;
        let inside = |(u, v): (f32, f32)| {
            let right = self.left + (self.size.0 - half).max(half);
            let bottom = self.top + (self.size.1 - 10.).max(10.);
            (
                u.clamp(self.left + half, right),
                v.clamp(self.top + 10., bottom),
            )
        };
        let mut best = inside((x, y - 17.));
        let mut cost = f32::INFINITY;
        // 元の位置から近い四角形の周上だけ調べ、大きな図でも探索量を制限する。
        for ring in 0..=10 {
            let radius = ring as f32 * 8.;
            if radius * radius >= cost {
                break;
            }
            for i in -ring..=ring {
                let offset = i as f32 * 8.;
                for (dx, dy) in [
                    (offset, -radius),
                    (offset, radius),
                    (-radius, offset),
                    (radius, offset),
                ] {
                    let point = inside((x + dx, y - 17. + dy));
                    let score = dx * dx + dy * dy;
                    if score < cost && self.free(point, half) {
                        cost = score;
                        best = point;
                    }
                }
            }
        }
        self.cover(
            (best.0 - half - 1., best.1 - 11.),
            (best.0 + half + 1., best.1 + 11.),
        );
        best
    }
}

#[test]
fn crowded_route_badges_fit_both_sides() {
    for left in [5, 345] {
        let mut space = BadgeSpace::new([left, 110, 330, 120]);
        let x = left as f32;
        space.cover((x + 119., 177.), (x + 131., 189.));
        for y in [158., 183., 208.] {
            space.cover((x + 150., y - 7.), (x + 175., y + 7.));
            space.line((x + 131., 183.), (x + 150., y));
        }
        let mut placed = Vec::new();
        for y in [170., 183., 196., 177.] {
            let (u, v) = space.place((x + 140., y), 24.);
            assert!((x + 12.0..=x + 318.).contains(&u) && (120.0..=220.).contains(&v));
            for &(a, b) in &placed {
                let (dx, dy): (f32, f32) = (u - a, v - b);
                assert!(dx.abs() >= 24. || dy.abs() >= 20.);
            }
            placed.push((u, v));
        }
    }
}

#[test]
fn internal_pool_leaves_space_for_child_changes() {
    let mut space = BadgeSpace::new([5, 110, 330, 120]);
    let mut symbol = crate::node_symbol::NodeSymbol::plain(flow_domain::NodeKind::Pool);
    symbol.internal_pool = true;
    space.node(&symbol, ((90., 120.), (255., 220.)));
    assert!(!space.free((49., 170.), 12.));
    assert_eq!(space.place((175., 187.), 64.), (175., 170.));
    assert_eq!(space.place((293., 187.), 64.), (293., 170.));
}
