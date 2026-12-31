//! Judges for the programs that sigrok's own decoders do not cover: community
//! sigrok decoders, which `chip/harness/outside_decoders.sh` fetches at pinned
//! commits (into `software/target/outside-decoders`, or `$OUTSIDE_DECODERS`). They share
//! no code with ferisc.
//!
//! Pads are recorded as in `tests/sigrok/`.

mod bench;

mod avionics;
mod devices;
mod streams;
mod vehicles;
