use flow_domain::ElementId;

pub(crate) struct Gesture {
    moved: bool,
    pub(crate) free: bool,
    pub(crate) preview: Option<crate::drag_preview::DragPreview>,
    pub(crate) connect: bool,
    pub(crate) start: (i32, i32),
    pub(crate) target: Option<ElementId>,
    pub(crate) last: (i32, i32),
}
impl Gesture {
    pub(crate) fn new(start: (i32, i32), target: Option<ElementId>, connect: bool) -> Self {
        Self {
            start,
            last: start,
            target,
            connect,
            moved: false,
            free: false,
            preview: None,
        }
    }
    pub(crate) fn update(&mut self, point: (i32, i32)) {
        self.last = point;
        // 始点まで引き返した接続を、始点を選ぶクリックに戻さない。
        self.moved = (self.connect && self.moved)
            || self.start.0.abs_diff(point.0) > 3
            || self.start.1.abs_diff(point.1) > 3;
    }
    pub(crate) fn moved(&self) -> bool {
        self.moved
    }
}
