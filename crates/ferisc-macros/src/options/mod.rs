//! Program options: the side-set width, the state machine settings of
//! `ferisc::config::Config` and the timing contract.

mod field_set;
mod inline_program;
mod option_value;
mod program_options;
mod timing_spec;

pub use inline_program::InlineProgram;
pub use option_value::OptionValue;
pub use program_options::ProgramOptions;
pub use timing_spec::TimingSpec;
