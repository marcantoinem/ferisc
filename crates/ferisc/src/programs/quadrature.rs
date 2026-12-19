//! Quadrature encoders (rotary knobs, motor encoders): two square waves a
//! quarter period apart, whose order gives the direction.

use crate::prelude::*;

/// What a change of the (B, A) pins from one sample to the next means.
#[derive(Clone, Copy)]
enum Change {
    Up,
    Down,
    None,
}

/// The signed position of a count returned by [`counter`].
pub const fn position(count: u32) -> i32 {
    (count ^ 1 << 31) as i32
}

/// Indexed by the previous (B, A) state times 4 plus the new one. Forward is
/// 00, 01, 11, 10: A leads B. Two bits changing at once is a missed step
/// and counts nothing.
const CHANGES: [Change; 16] = {
    use Change::{Down as D, None as N, Up as U};
    [N, U, D, N, D, N, N, U, U, N, N, D, N, D, U, N]
};

/// Address of the jump table: the start of page 1, so that page 0 can set
/// the count up.
const TABLE: u8 = 32;

/// Counter, four counts per cycle of A: IN starts at A, and B is the next
/// GPIO. For each word the host queues (any value), the program returns
/// the count, which [`position`] turns into a signed position.
///
/// The count is Y, offset by 2^31: `jmp y--` does not decrement a Y of 0,
/// so the count must not cross 0 (nor all ones, where an increment would
/// stop). The program sets it up itself, from address 0, at every start
/// and restart.
///
/// It jumps through a table of 16 instructions at address 32, indexed by
/// the previous and the new state of the pins, so it must be loaded at
/// address 0 (it cannot be relocated). A turn of its loop takes 12 to 17
/// steps, and the pins must hold each state for at least that long.
#[program(shift(in_right = false, out_right = true), timing(steps = [], computed_jump))]
pub fn counter() {
    y = 1;
    y = reverse(y); // 2^31: position 0
    shift_in(pins, 2); // the state the pins start in (ISR is 0 after a restart)
    osr = isr;
    place(TABLE); // running on from here takes entry 0: no change
    'update: {
        'up: {
            'down: {
                for change in CHANGES {
                    match change {
                        Change::Up => break 'up,
                        Change::Down => break 'down,
                        Change::None => break 'update,
                    }
                }
            }
            if dec(y) {
                break 'update;
            }
            break 'update;
        }
        y = !y; // up: y + 1 = !(!y - 1)
        if dec(y) {}
        y = !y;
    }
    x = !status; // not 0 when the host asked for the count
    if x != 0 {
        x = osr; // keep the state across the pull
        pull();
        osr = x;
        isr = y;
        push();
    }
    // ISR = TABLE + previous state × 4 + new state.
    x = TABLE >> 4;
    isr = x;
    shift_in(osr, 2); // the previous state: the low bits of OSR
    shift_in(pins, 2);
    osr = isr;
    pc = isr;
}

/// Encoder simulator: samples of (B, A) for `parallel::out(2, steps)`
/// (16 to a word), from position `from` (state 00 at a multiple of 4)
/// through each signed number of `moves` in turn, one state per sample;
/// the last word is padded with the final state. Feeds [`counter`], or a
/// motor controller's encoder input under test.
pub fn pattern(from: i32, moves: &[i32]) -> Vec<u32> {
    const FORWARD: [u32; 4] = [0b00, 0b01, 0b11, 0b10];
    let mut at = from;
    let mut states = vec![FORWARD[at.rem_euclid(4) as usize]];
    for &m in moves {
        for _ in 0..m.unsigned_abs() {
            at += m.signum();
            states.push(FORWARD[at.rem_euclid(4) as usize]);
        }
    }
    let last = *states.last().unwrap();
    while states.len() % 16 != 0 {
        states.push(last);
    }
    states.chunks(16).map(|c| c.iter().enumerate().fold(0, |w, (i, &s)| w | s << (2 * i))).collect()
}
