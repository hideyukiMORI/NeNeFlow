use crate::{ElementId, GuideKey};

pub enum GuideChange<'a> {
    Owner(&'a ElementId, &'a str),
    Document(&'a ElementId, &'a str),
    Transfer(&'a GuideKey, &'a ElementId),
    Dismiss(&'a GuideKey),
}
