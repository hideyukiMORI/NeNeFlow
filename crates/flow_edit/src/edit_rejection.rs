use flow_domain::{DiagramRejection, DuplicateId, InvalidId, LayoutRejection};

#[derive(Debug, PartialEq, Eq)]
pub enum EditRejection {
    ReadOnly,
    EmptyName,
    InvalidLayout(LayoutRejection),
    InvalidId(InvalidId),
    DuplicateId(DuplicateId),
    IdExhausted,
    Diagram(DiagramRejection),
}

impl From<DiagramRejection> for EditRejection {
    fn from(reason: DiagramRejection) -> Self {
        match reason {
            DiagramRejection::DuplicateId(id) => Self::DuplicateId(id),
            DiagramRejection::InvalidLayout(layout) => Self::InvalidLayout(layout),
            DiagramRejection::TaskNameRequired => Self::EmptyName,
            DiagramRejection::InvalidLane
            | DiagramRejection::AlignmentOverlap
            | DiagramRejection::UnknownNode
            | DiagramRejection::UnknownFlow
            | DiagramRejection::MissingBounds
            | DiagramRejection::InvalidSource
            | DiagramRejection::InvalidTarget
            | DiagramRejection::InvalidCondition
            | DiagramRejection::InvalidDefault
            | DiagramRejection::InvalidOutgoing => Self::Diagram(reason),
        }
    }
}
