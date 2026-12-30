//! sht1x: Sensirion SHT1x measurement host (see TASKS.md).
//!
//! SCK is GPIO 8, the side-set pin. DATA is GPIO 0, open drain: its output
//! value stays 0 and the program pulls it low with its direction (SET and
//! OUT are DATA, as directions), IN starts at DATA.
//!
//! Steps are 1 us (`CLKDIV` 59). Every SCK phase is at least 3 steps.
//!
//! The host queues the command byte (bits 7:0 of a word, e.g. 0x03 for a
//! temperature, 0x05 for a humidity measurement). The program sends the
//! transmission start and the command, clocks the ACK, waits for the sensor
//! to release DATA and then to pull it low (measurement done), reads MSB
//! (ACK), LSB (ACK) and CRC (no ACK), and pushes MSB << 16 | LSB << 8 | CRC.

use ferisc::config::Pins;
use ferisc::prelude::*;

/// 1 us steps: 60 system clocks.
pub const CLKDIV: u32 = 59;

/// SCK on GPIO 8 (side-set), DATA on GPIO 0 (SET, OUT, IN).
pub fn pins() -> Pins {
    Pins {
        out_base: 0,
        set_base: 0,
        side_base: 8,
        in_base: 0,
        jmp_pin: 0,
    }
}

/// Reads one byte, SCK low on entry (DATA already set by the sensor), and
/// clocks the 9th bit: DATA pulled low by us if `ack`, released otherwise.
/// Leaves SCK low, DATA released.
#[fragment]
fn read_byte(ack: bool) {
    #[side(0)]
    #[delay(2)]
    x = 7;
    #[side(0)]
    for _ in 0..=x {
        nop().side(1).delay(1); // SCK rises
        shift_in(pins, 1).side(1); // sample 2 us after the rising edge
        nop().side(0).delay(1); // SCK falls; low for 3 steps with the jmp
    }
    if ack {
        set(pindirs, 1).side(0).delay(1); // ACK: DATA low while SCK is low
    } else {
        nop().side(0).delay(1);
    }
    nop().side(1).delay(2); // 9th clock
    nop().side(0); // SCK falls
    set(pindirs, 0).side(0).delay(1); // release DATA while SCK is low
}

#[program(
    side_set = 1,
    set_count = 1,
    out_count = 1,
    shift(in_right = false, out_right = false),
    timing(steps = [1, 2, 3, 4, 5, 6], after_wait = [4])
)]
pub fn sht1x_host() {
    loop {
        pull().side(0);
        #[side(0)]
        osr = !osr; // a 1 bit releases DATA: direction 0
        shift_out(null, 24).side(0); // the command is in bits 7:0
        // Transmission start.
        nop().side(1).delay(2); // SCK high
        set(pindirs, 1).side(1).delay(2); // DATA low while SCK is high
        nop().side(0).delay(2); // SCK low
        nop().side(1).delay(2); // SCK high
        set(pindirs, 0).side(1).delay(2); // DATA high while SCK is high
        // Command, most significant bit first.
        #[side(0)]
        x = 7; // SCK low
        #[side(0)]
        for _ in 0..=x {
            shift_out(pindirs, 1).side(0).delay(1); // DATA while SCK is low
            nop().side(1).delay(2); // SCK high
        }
        // SCK fell after the 8th bit: release DATA for the sensor's ACK.
        set(pindirs, 0).side(0).delay(1);
        nop().side(1).delay(2); // 9th clock (ACK)
        nop().side(0).delay(2); // SCK low
        wait(pin(0) == 1).side(0); // the sensor releases DATA
        wait(pin(0) == 0).side(0); // measurement done
        read_byte(true); // MSB
        read_byte(true); // LSB
        read_byte(false); // CRC
        push().side(0);
    }
}

/// The program, built.
pub fn program() -> Program {
    sht1x_host()
}

/// DATA output value 0 and released; SCK low.
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 0)), instr!(set(pindirs, 0))]
}
