//! The chip as the Rust side sees it: the Verilator model of the real RTL
//! (web/sim/sim.cpp), compiled separately by emscripten. In the page its C
//! API reaches this module as WebAssembly imports (module `chip`, wired in
//! app/ferisc.js); tests use a model of their own.

pub trait Chip {
    /// Resets the chip and keeps the last `trace_cycles` cycles.
    fn reset(&mut self, trace_cycles: u32);
    /// Host SPI pins: bit 0 SCK, 1 CS, 2 MOSI.
    fn set_host(&mut self, pins: u32);
    fn miso(&self) -> u32;
    /// Next edge of the system clock.
    fn half_tick(&mut self);
    /// The system clock's level.
    fn clk(&self) -> bool;
    /// What pad `gpio` reads when the chip does not drive it (see PadMode).
    fn set_pad(&mut self, gpio: u32, mode: u32, source: u32, half: u32, phase: u32);
    /// Plays runs (cycles << 1 | level) on pad `gpio`, `delay` cycles from now.
    fn pad_wave(&mut self, gpio: u32, runs: &[u32], delay: u32);
    /// Runs `cycles` cycles with the host idle; stops after a cycle where
    /// state machine `bp.0` reaches address `bp.1`. Returns the cycles run.
    fn run(&mut self, cycles: u32, bp: Option<(u8, u8)>) -> u32;
    /// Cycles recorded since reset, and how many the ring keeps.
    fn trace_written(&self) -> u64;
    fn trace_capacity(&self) -> u32;
    /// The first trace word (pads, host lines, IRQ flags: see
    /// web/sim/sim.cpp) of each cycle in [begin, end), all still in the ring.
    fn trace_pins(&self, begin: u64, end: u64) -> Vec<u32>;
}

#[cfg(target_arch = "wasm32")]
mod imports {
    #[link(wasm_import_module = "chip")]
    unsafe extern "C" {
        pub fn reset(trace_cycles: u32);
        pub fn set_host(pins: u32);
        pub fn miso() -> u32;
        pub fn half_tick();
        pub fn clk() -> u32;
        pub fn set_pad(gpio: u32, mode: u32, source: u32, half: u32, phase: u32);
        pub fn pad_wave(gpio: u32, runs: *const u32, count: u32, delay: u32);
        pub fn run(cycles: u32, bp_sm: u32, bp_pc: u32) -> u32;
        pub fn trace_written() -> f64;
        pub fn trace_capacity() -> u32;
        pub fn trace_pins(out: *mut u32, begin: f64, count: u32);
    }
}

/// The page's chip, through the imports.
#[cfg(target_arch = "wasm32")]
pub struct Wasm;

#[cfg(target_arch = "wasm32")]
impl Chip for Wasm {
    fn reset(&mut self, trace_cycles: u32) {
        unsafe { imports::reset(trace_cycles) }
    }
    fn set_host(&mut self, pins: u32) {
        unsafe { imports::set_host(pins) }
    }
    fn miso(&self) -> u32 {
        unsafe { imports::miso() }
    }
    fn half_tick(&mut self) {
        unsafe { imports::half_tick() }
    }
    fn clk(&self) -> bool {
        unsafe { imports::clk() != 0 }
    }
    fn set_pad(&mut self, gpio: u32, mode: u32, source: u32, half: u32, phase: u32) {
        unsafe { imports::set_pad(gpio, mode, source, half, phase) }
    }
    fn pad_wave(&mut self, gpio: u32, runs: &[u32], delay: u32) {
        unsafe { imports::pad_wave(gpio, runs.as_ptr(), runs.len() as u32, delay) }
    }
    fn run(&mut self, cycles: u32, bp: Option<(u8, u8)>) -> u32 {
        let (sm, pc) = bp.map_or((4, 0), |(s, p)| (u32::from(s), u32::from(p)));
        unsafe { imports::run(cycles, sm, pc) }
    }
    fn trace_written(&self) -> u64 {
        unsafe { imports::trace_written() as u64 }
    }
    fn trace_capacity(&self) -> u32 {
        unsafe { imports::trace_capacity() }
    }
    fn trace_pins(&self, begin: u64, end: u64) -> Vec<u32> {
        let mut out = vec![0u32; end.saturating_sub(begin) as usize];
        unsafe { imports::trace_pins(out.as_mut_ptr(), begin as f64, out.len() as u32) };
        out
    }
}
