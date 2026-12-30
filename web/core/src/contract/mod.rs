//! Timing contracts in the page: what `ferisc::timing` finds of a program
//! without running it (the step counts between the events of its timing, on
//! every path), the loader's check of a program against its contract
//! (`Contract::certify`, which refuses a program that would move a pin early
//! or late), and "make it late", which adds one step where a pin moves, for
//! the check to refuse.

mod contract_checker;
mod contract_text;
mod program_delayer;

pub use contract_checker::ContractChecker;
pub use contract_text::ContractText;
pub use program_delayer::ProgramDelayer;
