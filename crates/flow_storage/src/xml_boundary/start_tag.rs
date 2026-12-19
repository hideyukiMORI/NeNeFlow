use xml::{attribute::OwnedAttribute, common::TextPosition, name::OwnedName};

pub(super) struct StartTag<'a> {
    pub(super) name: &'a OwnedName,
    pub(super) attrs: &'a [OwnedAttribute],
    pub(super) position: TextPosition,
    pub(super) depth: usize,
}
