#[derive(Clone, Copy)]
pub(super) enum Element {
    Start,
    End,
    Step,
    Flow,
    Other,
}

impl Element {
    pub(super) fn named(local: &str) -> Self {
        match local {
            "startEvent" => Self::Start,
            "endEvent" => Self::End,
            "task" | "exclusiveGateway" => Self::Step,
            "sequenceFlow" => Self::Flow,
            _ => Self::Other,
        }
    }
}
