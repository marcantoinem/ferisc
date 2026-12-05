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

/// `EXEC` instructions that set the count to position 0: `set y, 1` and
/// `mov y, ::y` (bit reversed, 2^31).
pub fn setup() -> [u16; 2] {
    [crate::instr!(y = 1), crate::instr!(y = reverse(y))]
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

/// Counter, four counts per cycle of A: IN starts at A, and B is the next
/// GPIO. For each word the host queues (any value), the program returns
/// the count, which [`position`] turns into a signed position.
///
/// The count is Y, offset by 2^31: `jmp y--` does not decrement a Y of 0,
/// so the count must not cross 0 (nor all ones, where an increment would
/// stop). Before enabling, and after any restart, the host runs the two
/// [`setup`] instructions through `EXEC`: Y = 2^31, position 0.
///
/// The program must be loaded at address 0: it jumps through a table of
/// its first 16 instructions, indexed by the previous and the new state of
/// the pins. A turn of its loop takes 10 to 15 steps, and the pins must
/// hold each state for at least that long.
#[program(shift(in_right = false, out_right = true))]
pub fn counter() {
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
    shift_out(isr, 2); // the previous state, from OSR
    shift_in(pins, 2); // and the new one: ISR = previous × 4 + new
    osr = isr;
    pc = isr;
}
