//! Programs for the MicroPython host of the demo board (`firmware/ferisc.py`).
//!
//! A [`Module`] writes programs as a Python file; `firmware/programs.py` is
//! [`Module::standard`], written by `cargo run -p ferisc --example micropython`,
//! and `firmware/listeners.py` is [`Module::listeners`] (`... --example micropython
//! listeners`).

mod export;
mod module;

pub use export::Export;
pub use module::Module;
