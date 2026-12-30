//! The chip and the pads around it.

use super::breakpoint::Breakpoint;
use super::chip_state::ChipState;
use super::host_pins::HostPins;
use super::pad_setup::PadSetup;

/// Drives a chip: its host's SPI lines, its system clock and its pads.
///
/// # Guarantees
///
/// - Every cycle of the system clock is recorded in the trace, those of
///   [`run`](ChipDriver::run) and those of
///   [`drive_clock`](ChipDriver::drive_clock) alike.
pub trait ChipDriver {
    /// Resets the chip, its pads and its trace, which then keeps the last
    /// `trace_cycles` cycles or more.
    fn reset(&mut self, trace_cycles: u32);

    fn drive_host(&mut self, pins: HostPins);

    /// The next edge of the system clock.
    fn drive_clock(&mut self);

    fn drive_pad(&mut self, setup: PadSetup);

    /// Plays runs (`cycles << 1 | level`) on pad `gpio`, over its setup,
    /// `delay_cycles` from now; no run lets the pad go.
    fn play_wave(&mut self, gpio: u32, runs: &[u32], delay_cycles: u32);

    /// Runs `cycles` cycles with the host idle, or fewer: it stops after a
    /// cycle that reaches `breakpoint`. The result is the cycles run.
    fn run(&mut self, cycles: u32, breakpoint: Option<Breakpoint>) -> u32;

    fn state(&self) -> ChipState;

    /// The first trace word (pads, host lines, IRQ flags: see
    /// web/sim/sim.cpp) of each cycle from `begin_cycle` to before
    /// `end_cycle`.
    ///
    /// # Assumptions
    ///
    /// - The trace still holds every one of these cycles.
    fn trace_pins(&self, begin_cycle: u64, end_cycle: u64) -> Vec<u32>;
}
