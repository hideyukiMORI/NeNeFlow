#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod edit_rejection;
mod edit_session;
mod ids;

pub use edit_rejection::EditRejection;
pub use edit_session::EditSession;
pub use flow_domain::{DataPlacement, Edit};

#[cfg(test)]
mod tests;
