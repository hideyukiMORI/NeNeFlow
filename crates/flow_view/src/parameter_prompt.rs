use crate::canvas_text::CanvasText;
use flow_domain::{IoParameter, ParameterChange};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ParameterPrompt {
    Name,
    State,
    Collection,
    Remove,
}
impl ParameterPrompt {
    pub(crate) const FIELDS: [Self; 3] = [Self::Name, Self::State, Self::Collection];
    pub(crate) fn title(self, t: &CanvasText) -> &'static str {
        match self {
            Self::Name => t.name_label,
            Self::State => t.io_state,
            Self::Collection => t.kind,
            Self::Remove => t.io_remove,
        }
    }
    pub(crate) fn value(self, item: &IoParameter) -> Option<&str> {
        match self {
            Self::Name => item.name.as_deref(),
            Self::State => item.state.as_ref()?.name.as_deref(),
            Self::Collection | Self::Remove => None,
        }
    }
    pub(crate) fn change<'a>(
        self,
        text: Option<&'a str>,
        choice: Option<bool>,
        item: &'a IoParameter,
    ) -> ParameterChange<'a> {
        let value = text.filter(|s| !s.trim().is_empty());
        match self {
            Self::Name if text == item.name.as_deref() => ParameterChange::Name(text),
            Self::Name => ParameterChange::Name(value),
            Self::State => ParameterChange::StateName(value),
            Self::Collection => ParameterChange::Collection(choice),
            Self::Remove => ParameterChange::Remove,
        }
    }
}
