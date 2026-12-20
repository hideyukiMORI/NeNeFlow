use flow_domain::ElementId;

pub(crate) struct Gesture {
    pub(crate) start: (i32, i32),
    pub(crate) target: Option<ElementId>,
    pub(crate) last: (i32, i32),
}
impl Gesture {
    pub(crate) fn moved(&self) -> bool {
        self.start.0.abs_diff(self.last.0) > 3 || self.start.1.abs_diff(self.last.1) > 3
    }
}
