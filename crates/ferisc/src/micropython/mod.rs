//! Programs for the MicroPython host of the demo board (`host/ferisc.py`).
//!
//! A [`Module`] writes programs as a Python file; `host/programs.py` is
//! [`Module::standard`], written by `cargo run -p ferisc --example micropython`,
//! and `host/listeners.py` is [`Module::listeners`] (`... --example micropython
//! listeners`).

mod export;
mod module;

pub use export::Export;
pub use module::Module;
