use crate::{action::Action, canvas_text::CanvasText};
use flow_domain::{StoreAttributes, StoreField};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum StoreSetting {
    Capacity,
    Unlimited,
    State,
}

impl StoreSetting {
    pub(crate) const ALL: [Self; 3] = [Self::Capacity, Self::Unlimited, Self::State];
    pub(crate) const OPTIONS: [Action; 5] = [
        Action::BooleanChoice(None),
        Action::BooleanChoice(Some(true)),
        Action::BooleanChoice(Some(false)),
        Action::Accept,
        Action::Dismiss,
    ];
    pub(crate) fn column(self) -> i32 {
        match self {
            Self::Capacity => 0,
            Self::Unlimited => 1,
            Self::State => 2,
        }
    }
    pub(crate) fn choice_index(value: Option<bool>) -> i32 {
        match value {
            None => 0,
            Some(true) => 1,
            Some(false) => 2,
        }
    }
    pub(crate) fn choice_label(value: Option<bool>, t: &CanvasText) -> &'static str {
        match value {
            None => t.unset,
            Some(true) => t.yes,
            Some(false) => t.no,
        }
    }
    pub(crate) fn label(self, attrs: &StoreAttributes, t: &CanvasText) -> &'static str {
        match self {
            Self::Capacity if attrs.unlimited == Some(true) && attrs.capacity().is_some() => {
                t.kept_capacity
            }
            Self::Capacity => t.capacity,
            Self::Unlimited => t.unlimited,
            Self::State => t.store_state,
        }
    }
    pub(crate) fn value(self, attrs: &StoreAttributes) -> Option<&str> {
        match self {
            Self::Capacity => attrs.capacity(),
            Self::State => attrs.state.as_ref()?.name.as_deref(),
            Self::Unlimited => None,
        }
    }
    pub(crate) fn display<'a>(
        self,
        attrs: &'a StoreAttributes,
        t: &CanvasText,
    ) -> (&'static str, &'a str) {
        let value = if self == Self::Unlimited {
            Self::choice_label(attrs.unlimited, t)
        } else {
            self.value(attrs)
                .filter(|s| !s.is_empty())
                .unwrap_or(t.unset)
        };
        (self.label(attrs, t), value)
    }
    pub(crate) fn field(self, value: Option<&str>, unlimited: Option<bool>) -> StoreField<'_> {
        match self {
            Self::Capacity => StoreField::Capacity(value.filter(|s| !s.trim().is_empty())),
            Self::State => StoreField::StateName(value),
            Self::Unlimited => StoreField::Unlimited(unlimited),
        }
    }
}
