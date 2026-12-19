use crate::Diagrams;
use alloc::{string::String, sync::Arc};
pub enum Presentation {
    Message(String),
    Review(String, Arc<Diagrams>),
}
