use flow_domain::LoopMarker;

pub(crate) struct LoopLayout {
    pub(crate) dx: f64,
    pub(crate) scale: f64,
    pub(crate) marker: LoopMarker,
}

impl LoopLayout {
    pub(crate) fn new(marker: Option<LoopMarker>, collapsed: bool, w: f64, h: f64) -> Option<Self> {
        let marker = marker?;
        let scale = (h / 52.).min(w / if collapsed { 42. } else { 20. }).min(1.);
        if scale < 0.45 {
            return None;
        }
        Some(Self {
            marker,
            dx: if collapsed { 10. * scale } else { 0. },
            scale,
        })
    }

    pub(crate) fn height(&self) -> f64 {
        22. * self.scale
    }
    pub(crate) fn lines(&self) -> &'static [[i32; 4]] {
        match self.marker {
            LoopMarker::Sequential => &[[-6, -4, 6, -4], [-6, 0, 6, 0], [-6, 4, 6, 4]],
            LoopMarker::Parallel => &[[-4, -6, -4, 6], [0, -6, 0, 6], [4, -6, 4, 6]],
            LoopMarker::Standard => &[
                [-5, 3, -6, 0],
                [-6, 0, -5, -3],
                [-5, -3, -3, -5],
                [-3, -5, 0, -6],
                [0, -6, 3, -5],
                [3, -5, 5, -3],
                [5, -3, 6, 0],
                [6, 0, 5, 3],
                [5, 3, 3, 5],
                [3, 5, 0, 6],
                [0, 6, -3, 5],
                [-3, 5, -5, 3],
                [-5, 3, -5, 7],
                [-5, 3, -1, 3],
            ],
        }
    }
}
