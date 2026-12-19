#![no_std]
#![forbid(unsafe_code)]

extern crate std;

mod input_pair;
mod open_failure;
mod read_failure;

pub use input_pair::InputPair;
pub use open_failure::OpenFailure;
pub use read_failure::ReadFailure;
