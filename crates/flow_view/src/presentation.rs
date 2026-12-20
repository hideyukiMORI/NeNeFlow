use crate::Diagrams;
use alloc::{string::String, sync::Arc};
pub enum Presentation {
    Theme(Result<crate::Theme, &'static str>),
    Message(String),
    Review(String, Arc<Diagrams>),
}
