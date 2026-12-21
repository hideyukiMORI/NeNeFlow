use crate::canvas_text::CanvasText;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExternalNotice {
    SaveCopy,
    Attribute,
    Structure,
    Extension,
    Diagram,
    Annotation,
    Version,
    EditRules,
}

impl ExternalNotice {
    pub(crate) fn message(self, t: &CanvasText) -> &'static str {
        match self {
            Self::SaveCopy => t.import_copy,
            Self::Attribute => t.read_attribute,
            Self::Structure => t.read_structure,
            Self::Extension => t.read_extension,
            Self::Diagram => t.read_diagram,
            Self::Annotation => t.read_annotation,
            Self::Version => t.read_version,
            Self::EditRules => t.read_rules,
        }
    }
}
