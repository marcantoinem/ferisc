//! What a device plays on one pad.

use crate::trace::Waveform;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PadWave {
    pub gpio: u32,
    pub wave: Waveform,
}

impl PadWave {
    /// The wave of (level, cycles) runs, neighbours of one level merged.
    pub fn from_runs(gpio: u32, runs: &[(u32, u32)]) -> Self {
        let mut wave = Waveform::default();
        runs.iter()
            .for_each(|&(level, cycles)| wave.push(level, u64::from(cycles)));
        PadWave { gpio, wave }
    }

    /// The runs as the chip takes them: `cycles << 1 | level`.
    pub fn to_chip_runs(&self) -> Vec<u32> {
        let runs = self.wave.as_slice().iter();
        runs.map(|run| (run.length_cycles as u32) << 1 | run.level & 1)
            .collect()
    }
}
