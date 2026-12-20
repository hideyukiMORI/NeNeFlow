use crate::Diagrams;
use alloc::{string::String, sync::Arc};
pub enum Presentation {
    Grid(Result<crate::Grid, &'static str>),
    Theme(Result<crate::Theme, &'static str>),
    Message(String),
    Review(String, Arc<Diagrams>),
}
