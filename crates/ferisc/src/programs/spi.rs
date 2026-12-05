//! SPI: a master clocked by the side-set pin, and a target (slave).

use crate::prelude::*;

/// Mode 0 master: MOSI is the OUT pin, SCK the side-set pin, MISO the IN
/// pin. SCK stays low for `low_steps` and high for `high_steps` (1 to 16 each).
///
/// MOSI changes when SCK falls and MISO is sampled when SCK rises. The chip
/// sees its inputs two system clocks late (input synchroniser), so the low
/// phase must cover the device's output delay plus those two clocks.
///
/// Frames of `bits` bits (1 to 32), most significant bit first, with
/// autopull and autopush: the host queues one frame per word, at the top,
/// and reads the received frame at the bottom of a word.
#[program(
    side_set = 1,
    out_count = 1,
    shift(autopush, autopull, in_right = false, out_right = false, push_threshold = bits, pull_threshold = bits),
)]
pub fn master(low_steps: u8, high_steps: u8, bits: u8) {
    assert!(
        (1..=16).contains(&low_steps) && (1..=16).contains(&high_steps),
        "spi::master: phases of 1 to 16 steps"
    );
    loop {
        shift_out(pins, 1).side(0).delay(low_steps - 1);
        shift_in(pins, 1).side(1).delay(high_steps - 1);
    }
}

/// Mode 0 target (slave): IN starts at MOSI, then SCK, then CS (active
/// low); MISO is the OUT pin. Frames of `bits` bits (1 to 32), most
/// significant bit first: the host reads each received frame at the bottom
/// of an RX FIFO word (autopush), and queues the frames to send at the top
/// of TX FIFO words.
///
/// MOSI is sampled when SCK rises and MISO changes when it falls, 5 to 6
/// system clocks later (input synchroniser and up to three instructions at
/// the end of a frame). SCK runs up to clk / 12 (5 MHz at 60 MHz) in the
/// whole-chip test, which fails at clk / 10; leave room for the pads and
/// the master's own input delay, for example clk / 16. SCK edges while CS
/// is high are ignored, so other targets can share SCK and MOSI.
///
/// The next frame to send is taken from the TX FIFO when the previous one
/// ends, so a transfer's frames must be queued before it starts, as for a
/// hardware SPI target; when the FIFO is empty the frame is `X` (all ones,
/// a line that nobody drives). A transfer must be whole frames. To release
/// MISO while CS is high, run [`select`] on another state machine with its
/// SET pin on MISO (GPIO 0 to 7).
#[program(
    out_count = 1,
    shift(autopush, in_right = false, out_right = false, push_threshold = bits, pull_threshold = bits),
)]
pub fn target(bits: u8) {
    assert!((1..=32).contains(&bits), "spi::target: frames of 1 to 32 bits");
    x = !null;
    loop {
        if osr_empty() {
            pull().noblock();
        }
        shift_out(pins, 1);
        loop {
            wait(pin(1) == 1);
            if jmp_pin() {
                // CS is high: that edge is for another target.
                wait(pin(1) == 0);
                continue;
            }
            break;
        }
        shift_in(pins, 1);
        wait(pin(1) == 0);
    }
}

/// MISO driver control for [`target`]: drives the SET pin (MISO) while CS,
/// the IN pin, is low, and lets it go while CS is high.
#[program(set_count = 1)]
pub fn select() {
    loop {
        wait(pin(0) == 0);
        set(pindirs, 1);
        wait(pin(0) == 1);
        set(pindirs, 0);
    }
}
