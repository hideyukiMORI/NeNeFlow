#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod edit_rejection;
mod edit_session;

pub use edit_rejection::EditRejection;
pub use edit_session::EditSession;

#[cfg(test)]
mod tests;
