use alloc::{collections::BTreeMap, vec::Vec};
use flow_domain::{Bounds, ElementId, FlowNode, Process};

pub(crate) struct TaskInsets<'a>(BTreeMap<&'a ElementId, Vec<&'a Bounds>>);

impl<'a> TaskInsets<'a> {
    pub(crate) fn new(p: &'a Process) -> Self {
        let mut map = BTreeMap::<_, Vec<_>>::new();
        for node in p.visible_nodes() {
            if let (Some(a), Some(b)) = (node.attachment(), node.bounds()) {
                map.entry(&a.activity).or_default().push(b);
            }
        }
        Self(map)
    }

    /// 左、上、右、下の順。工程に対する比率で比較画面の倍率にも追従する。
    pub(crate) fn for_node(&self, node: &FlowNode) -> [f64; 4] {
        let mut result = [0_f64; 4];
        if let (Some(host), Some(events)) = (node.bounds(), self.0.get(node.id())) {
            for event in events {
                let (i, ratio) = intrusion(host, event);
                result[i] = result[i].max(ratio);
            }
        }
        result
    }
}

pub(crate) fn side_edge((x, y): (f64, f64), [left, top, right, bottom]: [f64; 4]) -> bool {
    (x - left).abs().min((x - right).abs()) < (y - top).abs().min((y - bottom).abs())
}

fn intrusion(host: &Bounds, event: &Bounds) -> (usize, f64) {
    let (cx, cy) = host.center();
    let (x, y) = event.center();
    let (w, h) = (host.width(), host.height());
    let sides = [cx - w / 2., cy - h / 2., cx + w / 2., cy + h / 2.];
    if side_edge((x, y), sides) {
        let overlap = (w + event.width()) / 2. - (x - cx).abs();
        (if x < cx { 0 } else { 2 }, overlap / w)
    } else {
        let overlap = (h + event.height()) / 2. - (y - cy).abs();
        (if y < cy { 1 } else { 3 }, overlap / h)
    }
}

pub(crate) fn task_text_rect(
    [left, top, right, bottom]: [f64; 4],
    (w, h): (f64, f64),
    (mark, repeat): (f64, f64),
) -> [f64; 4] {
    let space = |ratio: f64, size: f64| if ratio > 0. { ratio * size + 1. } else { 0. };
    let x = space(left, w).max(mark);
    let y = space(top, h);
    [
        x,
        y,
        (w - x - space(right, w)).max(0.),
        (h - y - space(bottom, h).max(repeat)).max(0.),
    ]
}

#[test]
fn boundary_insets_scale_and_reserve_loop_symbol_once() {
    let ratio = [0.1, 0., 0., 0.2];
    for scale in [0.4, 1., 1.5] {
        let w = 200. * scale;
        let h = 100. * scale;
        let [x, y, tw, th] = task_text_rect(ratio, (w, h), (0., 0.));
        assert!((x - 20. * scale - 1.).abs() < 1e-6);
        assert_eq!(y, 0.);
        assert!((tw + x - w).abs() < 1e-6);
        assert!((th + 1. - 80. * scale).abs() < 1e-6);
    }
    assert_eq!(
        task_text_rect(ratio, (200., 100.), (25., 22.)),
        [25., 0., 175., 78.]
    );
    assert_eq!(
        task_text_rect([0.; 4], (200., 100.), (25., 22.)),
        [25., 0., 175., 78.]
    );
    assert_eq!(
        task_text_rect([0.5; 4], (40., 40.), (0., 0.)),
        [21., 21., 0., 0.]
    );
}
