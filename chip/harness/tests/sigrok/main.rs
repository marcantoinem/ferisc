//! The lines that the protocol programs drive on the whole chip, decoded by
//! sigrok (libsigrokdecode, through `sigrok-cli`, in `nix develop .#sim`),
//! which shares no code with ferisc's encoders, decoders and device models.
//!
//! Each test records up to 8 pads once per system clock into a raw logic
//! capture (`software/target/tmp/sigrok/<test>.bin`, one byte per sample). It declares
//! the sample rate that turns the test's step rate back into the protocol's
//! real one, so the decoders also check the timing.

mod bench;

mod audio;
mod blind;
mod buses;
mod line_coded;
mod made_for_sigrok;
mod pulse_coded;
mod serial;
