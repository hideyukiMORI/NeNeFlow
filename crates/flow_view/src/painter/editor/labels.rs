type Area = ((f32, f32), (f32, f32));
const GAP: f32 = 4.;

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
