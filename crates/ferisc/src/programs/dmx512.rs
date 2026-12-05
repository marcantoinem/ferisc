//! DMX512 (stage lighting, USITT DMX512-A): a UART at 250 kbit/s with two
//! stop bits, and a break before every packet.

use crate::prelude::*;

/// Transmitter on the OUT and SET pin, to an RS-485 driver. Steps are 1 us
/// (`CLKDIV` 59 at 60 MHz), so a bit is 4 steps.
///
/// The host queues the number of slots minus one (the start code counts:
/// 512 channels are 513 slots), then one slot per word in bits 7 to 0, the
/// start code first (0 for dimmer data). The program sends the break (132
/// us low), the mark after break (12 us), and each slot as 8N2. Drive the
/// line high (`set(pins, 1)`) before enabling. The line idles high between
/// slots while the FIFO is empty, which DMX512 allows.
#[program(set_count = 1, out_count = 1)]
pub fn tx() {
    loop {
        pull();
        shift_out(x, 32);
        set(pins, 0); // break
        y = 3;
        for _ in 0..=y {
            nop().delay(31);
        }
        set(pins, 1).delay(11); // mark after break
        for _ in 0..=x {
            pull();
            set(pins, 0).delay(2); // start bit, with `y = 7`
            y = 7;
            #[delay(2)]
            for _ in 0..=y {
                shift_out(pins, 1);
            }
            set(pins, 1).delay(5); // two stop bits, with the jump and the next `pull`
        }
    }
}
