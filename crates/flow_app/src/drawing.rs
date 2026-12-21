use flow_edit::EditRejection;
use flow_view::{DiagramRejection, DrawingMessage, Language};

pub(super) fn reason(language: Language, error: EditRejection) -> &'static str {
    match error {
        EditRejection::ReadOnly => DrawingMessage::ReadEdit.text(language),
        EditRejection::EmptyName => DrawingMessage::TaskRequired.text(language),
        EditRejection::IdExhausted
        | EditRejection::InvalidId(_)
        | EditRejection::DuplicateId(_) => DrawingMessage::CreateId.text(language),
        EditRejection::InvalidLayout(_) => DrawingMessage::Position.text(language),
        EditRejection::Diagram(issue) => match issue {
            DiagramRejection::InvalidSource => DrawingMessage::EndSource.text(language),
            DiagramRejection::InvalidTarget => DrawingMessage::StartTarget.text(language),
            DiagramRejection::InvalidCondition => DrawingMessage::Condition.text(language),
            DiagramRejection::InvalidDefault => DrawingMessage::DefaultFlow.text(language),
            DiagramRejection::InvalidOutgoing => DrawingMessage::BranchOrder.text(language),
            DiagramRejection::UnknownNode | DiagramRejection::UnknownFlow => {
                DrawingMessage::SelectElement.text(language)
            }
            DiagramRejection::MissingBounds | DiagramRejection::InvalidLayout(_) => {
                DrawingMessage::Bounds.text(language)
            }
            DiagramRejection::DuplicateId(_) => DrawingMessage::DuplicateId.text(language),
            DiagramRejection::InvalidLane => DrawingMessage::LaneInvalid.text(language),
            DiagramRejection::AlignmentOverlap => DrawingMessage::Overlap.text(language),
            DiagramRejection::TaskNameRequired => DrawingMessage::TaskRequired.text(language),
        },
    }
}
