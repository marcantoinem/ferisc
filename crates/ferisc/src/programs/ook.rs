//! 433 MHz on-off keyed remotes (garage doors, sockets, doorbells) with
//! the EV1527 code, the most common in learning-code transmitters: the
//! host builds the waveform for [`parallel::out`](super::parallel::out)
//! (one pin, a sample every `T`), whose pin keys a transmitter module
//! (FS1000A and the like); a receiver module's data pin, timed by
//! [`pulse::levels`](super::pulse::levels), is decoded by
//! [`decode_ev1527`].
//!
//! [`encoder`] is the encoder chip itself, PT2262 (fixed code, tri-state
//! address pins) or EV1527: the host queues the code, the program makes
//! the pulses and the sync.

use crate::prelude::*;

/// The base period `T` of an EV1527 transmitter with its usual resistor,
/// in us (the code scales with it; receivers measure it from the sync).
pub const EV1527_T_US: u32 = 350;

/// Levels, one per `T`, of an EV1527 frame: the sync (1 T high, 31 T low)
/// then the 24 bits of `code` (20 address bits and 4 key bits), most
/// significant first, each 4 T: 1 T high then 3 T low for a 0, 3 T high
/// then 1 T low for a 1.
pub fn ev1527(code: u32) -> Vec<bool> {
    assert!(code < 1 << 24, "ook::ev1527: 24 bits");
    let mut levels = vec![true];
    levels.extend([false; 31]);
    for i in (0..24).rev() {
        let one = code >> i & 1 == 1;
        levels.extend([true, one, one, false]);
    }
    levels
}

/// Words for [`parallel::out`](super::parallel::out) with a width of 1:
/// `repeats` frames back to back (remotes send a code several times), then
/// the line low.
pub fn ev1527_words(code: u32, repeats: usize) -> Vec<u32> {
    let mut levels: Vec<u32> = (0..repeats).flat_map(|_| ev1527(code)).map(u32::from).collect();
    levels.push(1); // the sync that ends the last frame
    levels.extend([0; 31]);
    super::parallel::pack(1, &levels)
}

/// Decodes the EV1527 frames in a receiver's runs, as (level, us): every
/// code found after a sync, with `T` taken from the sync (1/32 of it).
pub fn decode_ev1527(runs: &[(bool, u32)]) -> Vec<u32> {
    let mut codes = Vec::new();
    let mut i = 0;
    while i + 1 < runs.len() {
        let (high, low) = (runs[i], runs[i + 1]);
        // A sync: a high run, then a low run 31 times as long.
        if high.0 && !low.0 && low.1 > 20 * high.1 && low.1 < 45 * high.1 {
            let t = (high.1 + low.1) / 32;
            let bits = &runs[i + 2..];
            let mut code = 0u32;
            let mut ok = bits.len() >= 48;
            for k in 0..24 {
                if !ok {
                    break;
                }
                let (h, l) = (bits[2 * k], bits[2 * k + 1]);
                let total = h.1 + l.1;
                ok = h.0 && !l.0 && total * 4 > 13 * t && total * 4 < 19 * t;
                code = code << 1 | u32::from(h.1 > 2 * t);
            }
            if ok {
                codes.push(code);
                i += 2 + 47; // the last bit's low run is not a sync
                continue;
            }
        }
        i += 1;
    }
    codes
}

/// Remote control encoder: the SET pin keys the transmitter (high =
/// carrier on). A frame is pulses of 4 `T`, a short one (1 `T` high, 3 `T`
/// low) for a 0 and a long one (3 `T` high, 1 `T` low) for a 1, then the
/// sync, 1 `T` high and 31 `T` low. `T` is `t_steps` steps (6 to 10):
/// 350 us, the EV1527's usual `T`, is 7 steps of 50 us (`CLKDIV` 2999 at
/// 60 MHz).
///
/// The host queues a word with the number of pulses minus one, then the
/// pulses, most significant first: [`pt2262_words`] (two pulses a
/// tri-state bit) and [`ev1527_frame_words`] (one pulse a bit). A word
/// starts each frame; frames queued back to back repeat with no gap, as
/// remotes send them while a key is held; the line stays low after the
/// last sync.
#[program(set_count = 1, shift(autopull, out_right = false, pull_threshold = 32), timing(steps = [t_steps, t_steps + 31, 3 * t_steps], data_dependent))]
pub fn encoder(t_steps: u8) {
    assert!((6..=10).contains(&t_steps), "ook::encoder: T of 6 to 10 steps");
    let t = t_steps;
    loop {
        pull();
        shift_out(y, 32);
        // Start once the first bits are in.
        pull();
        for _ in 0..=y {
            shift_out(x, 1);
            if x == 0 {
                set(pins, 1).delay(t - 1);
                set(pins, 0).delay(3 * t - 4);
            } else {
                set(pins, 1).delay(3 * t - 1);
                set(pins, 0).delay(t - 5);
            }
        }
        nop().delay(1);
        // Sync: 1 T high, 31 T low.
        set(pins, 1).delay(t - 1);
        set(pins, 0).delay(t - 6);
        x = t - 1;
        for _ in 0..=x {
            nop().delay(28);
        }
    }
}

/// A PT2262 (also SC5262, HX2262) address or data pin: tied low, high, or
/// left open (floating).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tri {
    Zero,
    One,
    Float,
}

/// The words for [`encoder`] of a PT2262 frame: the 12 tri-state bits A0
/// first, each two pulses (0: short short, 1: long long, floating: short
/// long).
pub fn pt2262_words(code: &[Tri; 12]) -> Vec<u32> {
    let pulses: Vec<bool> = code
        .iter()
        .flat_map(|t| match t {
            Tri::Zero => [false, false],
            Tri::One => [true, true],
            Tri::Float => [false, true],
        })
        .collect();
    pulse_words(&pulses)
}

/// The words for [`encoder`] of an EV1527 frame: the 24 bits of `code` (20
/// address bits then 4 key bits), most significant first, one pulse each.
pub fn ev1527_frame_words(code: u32) -> Vec<u32> {
    assert!(code < 1 << 24, "ook::ev1527_frame_words: 24 bits");
    pulse_words(&(0..24).rev().map(|i| code >> i & 1 == 1).collect::<Vec<_>>())
}

fn pulse_words(pulses: &[bool]) -> Vec<u32> {
    let mut words = vec![pulses.len() as u32 - 1];
    words.extend(pulses.chunks(32).map(|c| c.iter().enumerate().fold(0u32, |w, (i, &p)| w | u32::from(p) << (31 - i))));
    words
}
