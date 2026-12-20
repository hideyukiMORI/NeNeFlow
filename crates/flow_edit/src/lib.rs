#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod edit;
mod edit_rejection;
mod edit_session;
mod ids;

pub use edit::Edit;
pub use edit_rejection::EditRejection;
pub use edit_session::EditSession;

#[cfg(test)]
mod tests;
