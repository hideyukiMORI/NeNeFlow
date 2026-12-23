use crate::ElementId;
use alloc::string::String;

/// データ項目に明示された状態。空要素と状態の省略を区別する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataState {
    pub id: Option<ElementId>,
    pub name: Option<String>,
}

impl DataState {
    pub(crate) fn rename(state: &mut Option<Self>, name: Option<&str>) {
        let named = |s: &&str| !s.trim().is_empty();
        let name = name.filter(named);
        if state.as_ref().and_then(|s| s.name.as_deref()).filter(named) == name {
            return;
        }
        let id = state.take().and_then(|s| s.id);
        *state = (id.is_some() || name.is_some()).then(|| Self {
            id,
            name: name.map(Into::into),
        });
    }
}
