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
#[program(set_count = 1, out_count = 1, timing(steps = [4, 8, 9, 13, 35], data_dependent))]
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

/// What [`rx`] returns for a break (or any byte without its stop bit): no
/// slot word has bits in its low 24 bits.
pub const BREAK: u32 = u32::MAX;

/// Receiver, for fixtures and DMX recorders: the IN pin (from an RS-485
/// receiver) is also the `jmp_pin`. Steps of 1 us as for [`tx`]. Each slot
/// comes back as a word with the byte in bits 31 to 24; a break (a byte
/// whose stop bit is low: the line is held low for 88 us and more) comes
/// back as [`BREAK`], so the word after it is the start code, then the
/// channels in order. The second stop bit is not checked.
#[program(shift(in_right = true), timing(steps = [4, 6], after_wait = [6]))]
pub fn rx() {
    loop {
        wait(pin(0) == 0);
        // To the middle of bit 0: 1.5 bits.
        #[delay(4)]
        x = 7;
        #[delay(2)]
        for _ in 0..=x {
            shift_in(pins, 1);
        }
        if jmp_pin() {
            push();
        } else {
            isr = !null;
            push();
            wait(pin(0) == 1);
        }
    }
}
