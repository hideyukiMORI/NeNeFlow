use crate::Diagrams;
use alloc::{string::String, sync::Arc};
pub enum Presentation {
    Language(Result<crate::Language, &'static str>),
    Grid(Result<crate::Grid, &'static str>),
    Theme(Result<crate::Theme, &'static str>),
    Message(String),
    Review(String, Arc<Diagrams>),
}
