//! The chip with a device that answers.

use super::responder::{PadDrive, Responder};
use crate::chip::{Breakpoint, ChipDriver};

/// Cycles between two looks of a device at the pads: it reads each cycle of
/// a step from the trace, and what it drives applies from the end of the
/// step. So it answers within 67 ns, sooner than a real part's output delay.
const STEP_CYCLES: u32 = 4;

/// Longer than any run.
const ENDLESS_CYCLES: u32 = 1 << 30;

/// A wave of this delay starts now.
const NOW_CYCLES: u32 = 0;

/// Runs the chip with a device on its pads. The device drives a pad by
/// playing a level on it with no end: on an open-drain bus a low level pulls
/// the bus low, as an open-drain output does.
pub struct ResponderRunner<'a, C: ChipDriver> {
    chip: &'a mut C,
    responder: &'a mut dyn Responder,
    /// Membership Usage: what the device drives now, on a few pads.
    driven: Vec<PadDrive>,
}

impl<'a, C: ChipDriver> ResponderRunner<'a, C> {
    pub fn new(chip: &'a mut C, responder: &'a mut dyn Responder) -> Self {
        ResponderRunner {
            chip,
            responder,
            driven: Vec::new(),
        }
    }

    /// Runs `cycles` cycles, or fewer when it reaches `breakpoint`; the
    /// result is the cycles run. The device lets go of the pads at the end:
    /// what is left of the run is the chip's alone.
    pub fn run(mut self, cycles: u32, breakpoint: Option<Breakpoint>) -> u32 {
        let mut done = 0;
        while done < cycles {
            self.drive_pads();
            let step = STEP_CYCLES.min(cycles - done);
            let ran = self.run_step(step, breakpoint);
            done += ran;
            if ran < step {
                break;
            }
        }
        self.release_pads();
        done
    }
}

impl<C: ChipDriver> ResponderRunner<'_, C> {
    fn drive_pads(&mut self) {
        let drives = &self.responder.state().drives;
        for &drive in drives.iter().filter(|drive| !self.driven.contains(drive)) {
            let endless = drive.level.map(|level| ENDLESS_CYCLES << 1 | level & 1);
            self.chip
                .play_wave(drive.gpio, endless.as_slice(), NOW_CYCLES);
        }
        self.driven.clone_from(drives);
    }

    fn run_step(&mut self, cycles: u32, breakpoint: Option<Breakpoint>) -> u32 {
        let begin_cycle = self.chip.state().trace_written_cycles;
        let ran = self.chip.run(cycles, breakpoint);
        let seen = self
            .chip
            .trace_pins(begin_cycle, begin_cycle + u64::from(ran));
        seen.into_iter()
            .for_each(|pins| self.responder.respond(pins));
        ran
    }

    fn release_pads(&mut self) {
        for drive in self.driven.iter().filter(|drive| drive.level.is_some()) {
            self.chip.play_wave(drive.gpio, &[], NOW_CYCLES);
        }
    }
}
