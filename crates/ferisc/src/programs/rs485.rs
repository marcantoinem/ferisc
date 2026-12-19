//! RS-485 (and RS-422 multidrop) UART transmitter with the transceiver's
//! driver enable: Modbus RTU, DMX512 consoles, building automation. DE
//! goes high with the first start bit and low after the last stop bit of
//! the bytes queued back to back, so other nodes can answer.

use crate::prelude::*;

/// 8N1 transmitter: the OUT and SET pin is the transceiver's DI, side-set
/// its DE (and /RE tied to it). `steps_per_bit` steps per bit (6 to 16;
/// 8 with the fractional divider gives any baud rate). One byte per word
/// (at the bottom). DE stays high while bytes follow each other without a
/// gap and drops at the end of the stop bit of the last one; after an idle
/// time it rises one step before the start bit. For 8E1 or
/// two stop bits use [`uart::tx_frame`](super::uart::tx_frame)'s framing:
/// here `data_bits` (1 to 32) data bits, the parity bit included
/// ([`uart::with_parity`](super::uart::with_parity)). Drive DI high
/// (`set(pins, 1)`) before enabling.
#[program(side_set = 1, out_count = 1, set_count = 1, timing(steps = [1, steps_per_bit]))]
pub fn tx(steps_per_bit: u8, data_bits: u8) {
    assert!((6..=16).contains(&steps_per_bit), "rs485::tx: 6 to 16 steps per bit");
    assert!((1..=32).contains(&data_bits), "rs485::tx: 1 to 32 data bits");
    let hold = steps_per_bit - 2;
    pull().side(0);
    loop {
        // Start bit: this instruction, its delay, and `x = data_bits - 1`.
        set(pins, 0).side(1).delay(hold);
        #[side(1)]
        x = data_bits - 1;
        #[side(1)]
        for _ in 0..=x {
            shift_out(pins, 1).side(1).delay(hold);
        }
        // Stop bit: then another byte at once, or DE low until the next.
        set(pins, 1).side(1).delay(hold - 2);
        #[side(1)]
        x = status;
        if (x != 0).side(1) {
            nop().side(1);
            pull().side(0);
        } else {
            pull().side(1);
        }
    }
}
