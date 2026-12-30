//! j1850_pwm: SAE J1850 PWM transmitter (see TASKS.md).
//!
//! BUS+ on output GPIO 8 (high = active), BUS- on output GPIO 9 (low =
//! active). Both are the SET group (2 pins), so one `set pins` switches
//! them together: 0b01 is active, 0b10 passive.
//!
//! One step is 1 us (CLKDIV 59: 60 system clocks). Word format: the first
//! word of a frame is the number of bits minus one (CRC included), the
//! following words carry the bits, first bit in bit 31 of each word
//! (autopull, left shift). Bits left over in the last word are dropped by
//! the explicit `pull` of the next frame.

use ferisc::config::Pins;
use ferisc::prelude::*;

/// The CLKDIV register of the state machine: whole cycles in bits 15:0,
/// fraction (1/256) in bits 23:16 (docs/architecture.md, "clock divider").
/// 59: one step every 60 clocks, 1 us at 60 MHz.
pub const CLKDIV: u32 = 59;

/// SET value: BUS+ high, BUS- low.
const ACTIVE: u8 = 0b01;
/// SET value: BUS+ low, BUS- high.
const PASSIVE: u8 = 0b10;

/// J1850 PWM transmitter, 1 us steps.
///
/// Bit: active at 0, passive at 8 (a 1) or 16 (a 0), next bit at 24.
/// SOF: active at 0, passive at 32, first bit at 48. After the last bit
/// the bus stays passive for 128 us more, then the next frame's words
/// are pulled.
#[program(
    set_count = 2,
    shift(autopull, out_right = false),
    timing(steps = [8, 16, 32, 139, 147])
)]
fn j1850_pwm_tx() {
    set(pins, PASSIVE); // once, in case the bus was not made passive by init
    loop {
        pull(); // the bit count; drops what the previous frame left in OSR
        shift_out(x, 32);
        // Start of frame: 32 us active, 16 us passive.
        set(pins, ACTIVE).delay(31);
        set(pins, PASSIVE).delay(15);
        'bits: loop {
            set(pins, ACTIVE).delay(5); // t = 0
            shift_out(y, 1); // t = 6, autopull refills OSR as needed
            if y == 0 {
                // t = 7: jmp !y, lands here at t = 8
                nop().delay(7);
                set(pins, PASSIVE).delay(6); // t = 16
                if dec(x) {
                    // t = 23
                    continue 'bits;
                }
                break 'bits;
            } else {
                set(pins, PASSIVE).delay(14); // t = 8
                if dec(x) {
                    // t = 23
                    continue 'bits;
                }
                break 'bits;
            }
        }
        // End of frame: passive for 128 us more after the last bit time.
        nop().delay(31);
        nop().delay(31);
        nop().delay(31);
        nop().delay(31);
    }
}

/// The pin bases of the state machine.
pub fn pins() -> Pins {
    Pins { out_base: 8, set_base: 8, side_base: 8, in_base: 0, jmp_pin: 0 }
}

/// The program, built.
pub fn program() -> Program {
    j1850_pwm_tx()
}

/// Instructions the host runs on the state machine with EXEC: the bus
/// passive (BUS+ low, BUS- high) before the program starts.
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 2))]
}

/// CRC-8 of SAE J1850: polynomial 0x1D, initial value 0xFF, inverted.
pub fn crc8(bytes: &[u8]) -> u8 {
    let mut crc: u8 = 0xFF;
    for &b in bytes {
        crc ^= b;
        for _ in 0..8 {
            crc = if crc & 0x80 != 0 { (crc << 1) ^ 0x1D } else { crc << 1 };
        }
    }
    !crc
}

/// The words of one frame: the bit count minus one, then the bytes and
/// their CRC, most significant bit first, 32 bits a word from bit 31.
pub fn frame(bytes: &[u8]) -> Vec<u32> {
    let mut all = bytes.to_vec();
    all.push(crc8(bytes));
    let bits = all.len() as u32 * 8;
    let mut words = vec![bits - 1];
    for chunk in all.chunks(4) {
        let mut w = 0u32;
        for (i, &b) in chunk.iter().enumerate() {
            w |= u32::from(b) << (24 - 8 * i);
        }
        words.push(w);
    }
    words
}
