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
    timing(steps = [high_steps, low_steps]),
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
    timing(steps = [1, 2, 3], after_wait = [1, 2, 3]),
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
#[program(set_count = 1, timing(steps = [1], after_wait = [1]))]
pub fn select() {
    loop {
        wait(pin(0) == 0);
        set(pindirs, 1);
        wait(pin(0) == 1);
        set(pindirs, 0);
    }
}

/// Master in any SPI mode (0 to 3: CPOL is bit 1, CPHA bit 0): MOSI is the
/// OUT pin, SCK the side-set pin, MISO the IN pin. SCK idles at CPOL and
/// spends `idle_steps` at that level and `active_steps` at the other in
/// each bit (2 to 16 each). With CPHA 0 MOSI changes as SCK returns to
/// idle and MISO is read as SCK leaves it; with CPHA 1, the opposite. The
/// device's output must be stable 2 system clocks (input synchroniser)
/// before the read edge.
///
/// One frame of `bits` bits (1 to 32) per word, most significant first, at
/// the top of the TX word; the received frame is pushed at the bottom of a
/// word. SCK stays idle between frames (3 steps at least); chip select is
/// the host's (another GPIO through `EXEC`) or [`select`]-like programs'.
/// In modes 2 and 3 SCK is low until the state machine is enabled: enable
/// it before selecting the device.
#[program(side_set = 1, out_count = 1, shift(in_right = false, out_right = false), timing(steps = [2, active_steps, idle_steps, (mode & 1) * idle_steps + 3]))]
pub fn master_mode(mode: u8, idle_steps: u8, active_steps: u8, bits: u8) {
    assert!(mode <= 3, "spi::master_mode: modes 0 to 3");
    assert!(
        (2..=16).contains(&idle_steps) && (2..=16).contains(&active_steps),
        "spi::master_mode: phases of 2 to 16 steps"
    );
    assert!((1..=32).contains(&bits), "spi::master_mode: frames of 1 to 32 bits");
    let idle = mode >> 1;
    let active = 1 - idle;
    loop {
        pull().side(idle);
        #[side(idle)]
        x = bits - 1;
        if mode & 1 == 0 {
            #[side(active)]
            for _ in 0..=x {
                shift_out(pins, 1).side(idle).delay(idle_steps - 1);
                shift_in(pins, 1).side(active).delay(active_steps - 2);
            }
        } else {
            #[side(idle)]
            for _ in 0..=x {
                shift_out(pins, 1).side(active).delay(active_steps - 1);
                shift_in(pins, 1).side(idle).delay(idle_steps - 2);
            }
        }
        push().side(idle);
    }
}
