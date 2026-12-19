//! PDM (pulse density modulation): digital MEMS microphones, and 1-bit
//! audio or analog output through an RC filter.

use crate::prelude::*;

/// Microphone (MP34DT01, SPH0645 in PDM mode, ...): side-set is the clock
/// it needs (1 to 3.25 MHz typically), the IN pin its data. A sample is 2
/// steps: the clock is low for one step, then the data is read as the
/// clock rises (the microphone with SELECT low drives its data while the
/// clock is low; a second microphone with SELECT high on the same line
/// drives it while the clock is high, read it with another state machine
/// sampling on the falling edge). 32 samples per word, the first at the
/// top. The host filters them (CIC then FIR) into PCM. 2.4 MHz from 60 MHz:
/// `CLKDIV` 11 (steps of 12 clocks).
#[program(side_set = 1, shift(autopush, in_right = false, push_threshold = 32), timing(steps = [1]))]
pub fn mic() {
    loop {
        nop().side(0);
        shift_in(pins, 1).side(1);
    }
}

/// Output: one bit per step on the OUT pin, 32 per word, the first at the
/// top. The host computes the bit stream (a sigma-delta modulator); an RC
/// low-pass filter turns it into a voltage.
#[program(out_count = 1, shift(autopull, out_right = false, pull_threshold = 32), timing(steps = [1]))]
pub fn out() {
    loop {
        shift_out(pins, 1);
    }
}
