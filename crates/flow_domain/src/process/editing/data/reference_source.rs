use crate::ElementId;

pub(super) enum ReferenceSource {
    New(ElementId),
    Existing(ElementId),
    Store,
}
