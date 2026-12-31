//! Program builder: instructions with symbolic jump targets, resolved by
//! [`Builder::finish`]. `#[program]` expands to calls to it; it also works by
//! hand.

mod build_error;
mod emitted;
mod fragment;
mod item;
mod label;
mod linker;
mod program_builder;
mod reporter;
mod value;

pub use build_error::BuildError;
pub use emitted::Emitted;
pub use fragment::Fragment;
pub use label::Label;
pub use program_builder::Builder;
pub use value::Value;
