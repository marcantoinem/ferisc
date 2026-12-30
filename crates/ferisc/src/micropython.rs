//! Programs for the MicroPython host of the demo board (`host/ferisc.py`).
//!
//! [`module`] writes programs as a Python file; `host/programs.py` is
//! [`standard`], written by `cargo run -p ferisc --example micropython`, and
//! `host/listeners.py` is [`listeners`] (`... --example micropython listeners`).
//! The same call exports programs of your own:
//!
//! ```
//! use ferisc::{micropython, prelude::*};
//!
//! #[program(set_count = 1)]
//! fn blink() {
//!     loop {
//!         set(pins, 1).delay(9);
//!         set(pins, 0).delay(9);
//!     }
//! }
//!
//! let python = micropython::module(&[("blink", "a square wave, 20 steps", blink())]);
//! assert!(python.contains("blink = Program("));
//! ```

use crate::Program;
use crate::config::Pins;
use crate::programs::*;
use std::fmt::Write;

/// A Python module that defines each `(name, comment, program)` as a
/// `ferisc.Program`: its words, and its registers with every pin group at
/// GPIO 0. `Ferisc.setup` adds the pins and the clock divider.
pub fn module(programs: &[(&str, &str, Program)]) -> String {
    let mut out = String::from("from ferisc import Program\n");
    for (name, comment, program) in programs {
        let r = program.registers(0, Pins::default());
        out.push('\n');
        for line in comment.lines() {
            writeln!(out, "# {line}").unwrap();
        }
        writeln!(out, "{name} = Program(\n    (").unwrap();
        for words in program.instructions.chunks(8) {
            let words: Vec<String> = words.iter().map(|w| format!("0x{w:04X},")).collect();
            writeln!(out, "        {}", words.join(" ")).unwrap();
        }
        writeln!(
            out,
            "    ),\n    origin={},\n    execctrl=0x{:X},\n    shiftctrl=0x{:X},\n    pinctrl=0x{:X},\n    codectrl=0x{:X},\n    crcpoly=0x{:X},\n)",
            program.origin, r.execctrl, r.shiftctrl, r.pinctrl, r.codectrl, r.crcpoly
        )
        .unwrap();
    }
    out
}

/// The programs of `host/programs.py`.
pub fn standard() -> Vec<(&'static str, &'static str, Program)> {
    vec![
        (
            "uart_tx",
            "uart::tx(8): 8N1, 8 steps per bit. out = set = TX; run SET_PINS_1 first.",
            uart::tx(8),
        ),
        (
            "uart_rx",
            "uart::rx(8, 0): 8N1, 8 steps per bit. in_ = jmp = RX; the byte is word >> 24.\nIRQ flag 0 is a framing error.",
            uart::rx(8, 0),
        ),
        (
            "spi_master",
            "spi::master(2, 2, 8): mode 0, 4 steps per bit. out = MOSI, side = SCK, in_ = MISO.\nSend byte << 24, receive the byte.",
            spi::master(2, 2, 8),
        ),
        (
            "i2c_controller",
            "i2c::controller(2): 100 kHz with 1 MHz steps. set = in_ = SDA (GPIO 0 to 7), SCL is\nthe next GPIO; run SET_PINS_0 and SET_PINDIRS_0 first. Words: i2c::word in the crate.",
            i2c::controller(2),
        ),
        (
            "onewire_controller",
            "onewire::controller(): 1 MHz steps. set = out = in_ = the bus (GPIO 0 to 7); run\nSET_PINS_0 and SET_PINDIRS_0 first. Words: onewire::reset and onewire::byte in the crate.",
            onewire::controller(),
        ),
        (
            "ws2812_tx",
            "ws2812::tx(3, 4, 3): 8 MHz steps. side = the data line. One LED per word:\ngreen << 24 | red << 16 | blue << 8.",
            ws2812::tx(3, 4, 3),
        ),
        (
            "dmx512_tx",
            "dmx512::tx(): 1 MHz steps. out = set = TX; run SET_PINS_1 first. Send the number of\nslots - 1, then the slots, start code first.",
            dmx512::tx(),
        ),
        (
            "nec_rx",
            "nec::rx(): 128000 / 9 = 14222 Hz steps. in_ = jmp = the receiver's output. One word\nper frame: address, its inverse, command, its inverse, from bit 0.",
            nec::rx(),
        ),
        (
            "quadrature_counter",
            "quadrature::counter(): full speed (60 MHz steps). in_ = A, B is the next GPIO. Send\nany word, receive the position + 0x80000000.",
            quadrature::counter(),
        ),
        (
            "can_tx",
            "can::tx(): 10 steps per bit. out = set = TX, in_ = RX. Words: can.rs in the crate.",
            can::tx(),
        ),
        (
            "can_rx",
            "can::rx(1): 10 steps per bit. in_ = RX, out = set = TX. IRQ flag 1 is a CRC error.",
            can::rx(1),
        ),
        (
            "stamp_edges",
            "timed::stamp_edges(): CLKDIV 0. in_ = the pin. One word per edge, the shared clock\nwhen it was seen: rising, falling, rising, ...",
            timed::stamp_edges(),
        ),
        (
            "pulse_at",
            "timed::pulse_at(3): CLKDIV 0. set = the pin; run SET_PINDIRS_1 first. Send a time\n(Ferisc.now() + n): a 3-cycle pulse then.",
            timed::pulse_at(3),
        ),
        (
            "pins_at",
            "timed::pins_at(4): CLKDIV 0. out = the first of 4 pins; run SET_PINDIRS for them.\nSend a time, then the values the pins take at that time.",
            timed::pins_at(4),
        ),
        (
            "uart_tx_at",
            "timed::uart_tx_at(8): 8N1, 8 steps per bit. out = set = TX; run SET_PINS_1 first.\nSend a time, then the byte that starts at that time (within one step).",
            timed::uart_tx_at(8),
        ),
    ]
}

/// The programs of `host/listeners.py`: the passive ones that
/// `host/identify.py` loads to find out what an unknown bus is. Where a
/// program names a GPIO by its offset from the IN base, the offset is a
/// placeholder (1, 2) that the host replaces (`ferisc.Program.wired`).
pub fn listeners() -> Vec<(&'static str, &'static str, Program)> {
    vec![
        ("changes", "listen::changes(): full speed. in_ = the first of 8 GPIOs.", listen::changes()),
        ("relay_0", "listen::relay(0): full speed.", listen::relay(0)),
        ("relay_1", "listen::relay(1)", listen::relay(1)),
        ("relay_2", "listen::relay(2)", listen::relay(2)),
        ("levels", "pulse::levels(): in_ = jmp = the line.", pulse::levels()),
        ("period", "pulse::period(): in_ = jmp = the line.", pulse::period()),
        ("uart_8", "listen::uart(8, 0): 8 steps per bit. in_ = jmp = the line.", listen::uart(8, 0)),
        ("uart_9", "listen::uart(9, 0)", listen::uart(9, 0)),
        ("i2c", "listen::i2c(1, 0): full speed. in_ = SDA; SCL is offset 1.", listen::i2c(1, 0)),
        ("i2c_monitor", "i2c::monitor(0, 1): full speed. in_ = SDA, jmp = SCL.", i2c::monitor(0, 1)),
        ("spi_rise", "listen::spi(true, 1, 2): full speed. in_ = data, jmp = CS; SCK is offset 1, CS offset 2.", listen::spi(true, 1, 2)),
        ("spi_fall", "listen::spi(false, 1, 2)", listen::spi(false, 1, 2)),
        ("spi_frames_low", "listen::spi_frames(false): CPOL 0, full speed. in_ = SCK, jmp = CS.", listen::spi_frames(false)),
        ("spi_frames_high", "listen::spi_frames(true): CPOL 1", listen::spi_frames(true)),
        ("onewire", "listen::onewire(): 4 MHz steps. in_ = jmp = the bus.", listen::onewire()),
        ("can", "listen::can(0): 10 steps per bit, state machine 0. in_ = RX.", listen::can(0)),
        ("ps2", "ps2::rx(): 250 kHz steps. in_ = DATA; CLK is offset 1.", ps2::rx()),
        ("nec", "nec::rx(): 128000 / 9 Hz steps. in_ = jmp = the receiver's output.", nec::rx()),
        ("usb_rx", "usb::rx(10, 2): 15 MHz steps. in_ = D-. IRQ flag 2 is the end of packet.", usb::rx(10, 2)),
        (
            "usb_eop",
            "usb::half_duplex(10, 3, 2): 15 MHz steps, TX FIFO left empty. in_ = the lower GPIO of\nthe pair; D- is offset 0.",
            usb::half_duplex(10, 3, 2),
        ),
    ]
}
