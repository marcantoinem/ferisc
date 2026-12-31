//! Timing contracts in the page: the timing that `ferisc::timing` finds of a
//! program without running it, the loader's check against a contract
//! (`Contract::certify`), and "make it late", which adds one step where a pin
//! moves, for the check to refuse.

mod contract_checker;
mod contract_text;
mod program_delayer;

pub use contract_checker::ContractChecker;
pub use contract_text::ContractText;
pub use program_delayer::ProgramDelayer;
