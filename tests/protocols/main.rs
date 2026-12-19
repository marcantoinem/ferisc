//! The protocol programs of `ferisc::programs`, run on the whole chip
//! against models of the devices and buses they talk to. One module per
//! family of the catalog in [docs/programs.md](../../docs/programs.md):
//!
//! ```sh
//! cargo test --test protocols              # all of them
//! cargo test --test protocols serial::     # one family
//! cargo test --test protocols dmx512       # by name
//! ```
//!
//! 10BASE-T is in `tests/ethernet.rs`, and the captures checked by sigrok's
//! decoders in `tests/sigrok.rs`.
//!
//! GPIO 8 and up are `uo_out` bits 0 and up as outputs and `ui_in` bits 3
//! and up as inputs; GPIO 0 to 7 are `uio`.

mod common;

mod audio;
mod buses;
mod debug_probes;
mod displays;
mod infrared;
mod judged;
mod line_coded;
mod motion;
mod pulse_coded;
mod sensors;
mod serial;
