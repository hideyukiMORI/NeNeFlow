use crate::Language;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DrawingMessage {
    ReadEdit,
    TaskRequired,
    CreateId,
    Position,
    EndSource,
    StartTarget,
    Condition,
    DefaultFlow,
    BranchOrder,
    SelectElement,
    Bounds,
    DuplicateId,
    LaneInvalid,
    Overlap,
    Opening,
    Busy,
    Saving,
    NoUndo,
    NoRedo,
    ReadSave,
    ChoosePath,
    StartFailed,
    Interrupted,
    NotEditable,
    ReadFile,
    WriteFile,
    Extension,
    Conflict,
    Protected,
    MissingDiagram,
    Unsupported,
    TooLarge,
    UnsupportedSave,
    Verify,
}

impl DrawingMessage {
    pub fn text(self, language: Language) -> &'static str {
        let t = language.text();
        match self {
            Self::ReadEdit => t.diagnostics.read_edit,
            Self::TaskRequired => t.diagnostics.task_required,
            Self::CreateId => t.diagnostics.create_id,
            Self::Position => t.diagnostics.position,
            Self::EndSource => t.end_source,
            Self::StartTarget => t.diagnostics.start_target,
            Self::Condition => t.diagnostics.condition,
            Self::DefaultFlow => t.diagnostics.default_flow,
            Self::BranchOrder => t.diagnostics.branch_order,
            Self::SelectElement => t.diagnostics.select_element,
            Self::Bounds => t.diagnostics.bounds,
            Self::DuplicateId => t.diagnostics.duplicate_id,
            Self::LaneInvalid => t.diagnostics.lane_invalid,
            Self::Overlap => t.diagnostics.overlap,
            Self::Opening => t.opening,
            Self::Busy => t.diagnostics.busy,
            Self::Saving => t.saving,
            Self::NoUndo => t.diagnostics.no_undo,
            Self::NoRedo => t.diagnostics.no_redo,
            Self::ReadSave => t.diagnostics.read_save,
            Self::ChoosePath => t.diagnostics.choose_path,
            Self::StartFailed => t.diagnostics.start_failed,
            Self::Interrupted => t.diagnostics.interrupted,
            Self::NotEditable => t.diagnostics.not_editable,
            Self::ReadFile => t.diagnostics.read_file,
            Self::WriteFile => t.diagnostics.write_file,
            Self::Extension => t.diagnostics.extension,
            Self::Conflict => t.diagnostics.conflict,
            Self::Protected => t.diagnostics.protected,
            Self::MissingDiagram => t.diagnostics.missing_diagram,
            Self::Unsupported => t.diagnostics.unsupported,
            Self::TooLarge => t.diagnostics.too_large,
            Self::UnsupportedSave => t.diagnostics.unsupported_save,
            Self::Verify => t.diagnostics.verify,
        }
    }
}

#[test]
fn drawing_diagnostics_have_text_in_every_language() {
    use DrawingMessage as M;
    for language in Language::ALL {
        for message in [
            M::ReadEdit,
            M::TaskRequired,
            M::CreateId,
            M::Position,
            M::EndSource,
            M::StartTarget,
            M::Condition,
            M::DefaultFlow,
            M::BranchOrder,
            M::SelectElement,
            M::Bounds,
            M::DuplicateId,
            M::LaneInvalid,
            M::Overlap,
            M::Opening,
            M::Busy,
            M::Saving,
            M::NoUndo,
            M::NoRedo,
            M::ReadSave,
            M::ChoosePath,
            M::StartFailed,
            M::Interrupted,
            M::NotEditable,
            M::ReadFile,
            M::WriteFile,
            M::Extension,
            M::Conflict,
            M::Protected,
            M::MissingDiagram,
            M::Unsupported,
            M::TooLarge,
            M::UnsupportedSave,
            M::Verify,
        ] {
            let value = message.text(language);
            assert!(!value.trim().is_empty() && !value.contains('\0'));
        }
    }
}
