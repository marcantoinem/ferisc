//! Devices that send, on the chip's pads.

use super::sender_selector::SenderSelector;
use crate::chip::ChipDriver;
use serde_json::Value;

/// A device starts to send this long after it is asked to.
const DELAY_CYCLES: u32 = 2;

/// Plays what a device sends on the chip's pads.
pub struct DevicePlayer<'a, C: ChipDriver> {
    chip: &'a mut C,
}

impl<'a, C: ChipDriver> DevicePlayer<'a, C> {
    pub fn new(chip: &'a mut C) -> Self {
        DevicePlayer { chip }
    }

    /// Plays the message of a device's setup, from now; the result is the
    /// cycles until its longest wave ends. Only a device that sends plays
    /// anything.
    pub fn play(&mut self, setup: &Value) -> u32 {
        let sender = SenderSelector::new(setup).select();
        let waves = sender.map(|sender| sender.send()).unwrap_or_default();
        for wave in &waves {
            self.chip
                .play_wave(wave.gpio, &wave.to_chip_runs(), DELAY_CYCLES);
        }
        let lengths = waves.iter().map(|wave| wave.wave.length_cycles() as u32);
        lengths.max().unwrap_or(0) + DELAY_CYCLES
    }
}
