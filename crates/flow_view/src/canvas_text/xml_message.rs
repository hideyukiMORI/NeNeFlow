use crate::Language;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum XmlMessage {
    Canceled,
    Syntax,
    Doctype,
    Root,
    Depth,
    Elements,
    Value,
    Namespaces,
    DuplicateAttribute,
    DuplicateCondition,
    MisplacedCondition,
    NestedCondition,
    ProcessCount,
    OutsideProcess,
    InvalidId,
    InvalidEdge,
    InvalidShape,
    InvalidBounds,
    DuplicateShape,
    DuplicateEdge,
    Waypoint,
    InvalidDefault,
    InvalidOutgoing,
    MissingSource,
    MissingTarget,
    InvalidSource,
    InvalidTarget,
}

impl XmlMessage {
    pub fn text(self, language: Language) -> &'static str {
        let t = language.text();
        match self {
            Self::Canceled => t.diagnostics.canceled,
            Self::Syntax => t.diagnostics.syntax,
            Self::Doctype => t.diagnostics.doctype,
            Self::Root => t.diagnostics.root,
            Self::Depth => t.diagnostics.depth,
            Self::Elements => t.diagnostics.elements,
            Self::Value => t.diagnostics.value,
            Self::Namespaces => t.diagnostics.namespaces,
            Self::DuplicateAttribute => t.diagnostics.duplicate_attribute,
            Self::DuplicateCondition => t.diagnostics.duplicate_condition,
            Self::MisplacedCondition => t.diagnostics.misplaced_condition,
            Self::NestedCondition => t.diagnostics.nested_condition,
            Self::ProcessCount => t.diagnostics.process_count,
            Self::OutsideProcess => t.diagnostics.outside_process,
            Self::InvalidId => t.diagnostics.invalid_id,
            Self::InvalidEdge => t.diagnostics.invalid_edge,
            Self::InvalidShape => t.diagnostics.invalid_shape,
            Self::InvalidBounds => t.diagnostics.invalid_bounds,
            Self::DuplicateShape => t.diagnostics.duplicate_shape,
            Self::DuplicateEdge => t.diagnostics.duplicate_edge,
            Self::Waypoint => t.diagnostics.waypoint,
            Self::InvalidDefault => t.diagnostics.invalid_default,
            Self::InvalidOutgoing => t.diagnostics.invalid_outgoing,
            Self::MissingSource => t.diagnostics.missing_source,
            Self::MissingTarget => t.diagnostics.missing_target,
            Self::InvalidSource => t.diagnostics.invalid_source,
            Self::InvalidTarget => t.diagnostics.invalid_target,
        }
    }
}

#[test]
fn xml_diagnostics_have_text_in_every_language() {
    use XmlMessage as M;
    for language in Language::ALL {
        for message in [
            M::Canceled,
            M::Syntax,
            M::Doctype,
            M::Root,
            M::Depth,
            M::Elements,
            M::Value,
            M::Namespaces,
            M::DuplicateAttribute,
            M::DuplicateCondition,
            M::MisplacedCondition,
            M::NestedCondition,
            M::ProcessCount,
            M::OutsideProcess,
            M::InvalidId,
            M::InvalidEdge,
            M::InvalidShape,
            M::InvalidBounds,
            M::DuplicateShape,
            M::DuplicateEdge,
            M::Waypoint,
            M::InvalidDefault,
            M::InvalidOutgoing,
            M::MissingSource,
            M::MissingTarget,
            M::InvalidSource,
            M::InvalidTarget,
        ] {
            let value = message.text(language);
            assert!(!value.trim().is_empty() && !value.contains('\0'));
        }
    }
}
