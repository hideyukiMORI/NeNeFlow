#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;
extern crate std;

mod preference;
pub use preference::{
    PreferenceFailure, load_grid, load_language, load_theme, store_grid, store_language,
    store_theme,
};

mod bpmn;
mod document_access;
mod import_limit;
pub use document_access::DocumentAccess;
pub use import_limit::ImportLimit;
mod bpmn_failure;
pub use bpmn::{read_bpmn, write_bpmn};
pub use bpmn_failure::BpmnFailure;
mod document_file;
mod ledger;
mod manual;
pub use manual::manual_available;
mod ledger_failure;
pub use ledger::Ledger;
pub use ledger_failure::LedgerFailure;
mod file_failure;
pub use document_file::{DocumentFile, create_preview};
pub use file_failure::FileFailure;
mod input_pair;
mod open_failure;
mod read_failure;

pub use input_pair::InputPair;
pub use open_failure::OpenFailure;
pub use read_failure::ReadFailure;

mod pair_failure;
mod parsed_pair;
pub use parsed_pair::ParsedPair;
mod xml_boundary;
mod xml_failure;
mod xml_rejection;

pub use pair_failure::PairFailure;
pub use xml_failure::XmlFailure;
pub use xml_rejection::XmlRejection;
