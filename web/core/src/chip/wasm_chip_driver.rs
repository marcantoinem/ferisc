//! The page's chip.

use super::breakpoint::Breakpoint;
use super::chip_driver::ChipDriver;
use super::chip_state::ChipState;
use super::host_pins::HostPins;
use super::pad_setup::PadSetup;

/// The state machine number that no breakpoint of the model stops on.
const NO_STATE_MACHINE: u32 = 4;

#[link(wasm_import_module = "chip")]
unsafe extern "C" {
    safe fn reset(trace_cycles: u32);
    safe fn set_host(pins: u32);
    safe fn miso() -> u32;
    safe fn half_tick();
    safe fn clk() -> u32;
    safe fn set_pad(gpio: u32, mode: u32, source: u32, half: u32, phase: u32);
    fn pad_wave(gpio: u32, runs: *const u32, count: u32, delay: u32);
    safe fn run(cycles: u32, bp_sm: u32, bp_pc: u32) -> u32;
    safe fn trace_written() -> f64;
    safe fn trace_capacity() -> u32;
    fn trace_pins(out: *mut u32, begin: f64, count: u32);
}

/// Drives the page's chip, through the imports. There is one: every value
/// of this type drives the same.
pub struct WasmChipDriver;

impl ChipDriver for WasmChipDriver {
    fn reset(&mut self, trace_cycles: u32) {
        reset(trace_cycles)
    }

    fn drive_host(&mut self, pins: HostPins) {
        set_host(pins.to_bits())
    }

    fn drive_clock(&mut self) {
        half_tick()
    }

    fn drive_pad(&mut self, setup: PadSetup) {
        set_pad(
            setup.gpio,
            setup.mode as u32,
            setup.source,
            setup.half_cycles,
            setup.phase_cycles,
        )
    }

    fn play_wave(&mut self, gpio: u32, runs: &[u32], delay_cycles: u32) {
        // SAFETY: the import reads `runs.len()` words from `runs`.
        unsafe { pad_wave(gpio, runs.as_ptr(), runs.len() as u32, delay_cycles) }
    }

    fn run(&mut self, cycles: u32, breakpoint: Option<Breakpoint>) -> u32 {
        let (state_machine, address) = breakpoint.map_or((NO_STATE_MACHINE, 0), |b| {
            (u32::from(b.state_machine), u32::from(b.address))
        });
        run(cycles, state_machine, address)
    }

    fn state(&self) -> ChipState {
        ChipState {
            miso: miso(),
            clock_high: clk() != 0,
            trace_written_cycles: trace_written() as u64,
            trace_capacity_cycles: trace_capacity(),
        }
    }

    fn trace_pins(&self, begin_cycle: u64, end_cycle: u64) -> Vec<u32> {
        let mut words = vec![0u32; end_cycle.saturating_sub(begin_cycle) as usize];
        // SAFETY: the import writes `words.len()` words into `words`.
        unsafe { trace_pins(words.as_mut_ptr(), begin_cycle as f64, words.len() as u32) };
        words
    }
}
