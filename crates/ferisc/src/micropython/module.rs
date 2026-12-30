//! A Python file of programs.

use super::Export;
use crate::programs::*;
use std::fmt;

/// A Python module that defines programs for `host/ferisc.py`.
///
/// # Guarantees
///
/// The programs are defined in the order given.
///
/// # Examples
///
/// A module of programs of your own:
///
/// ```
/// use ferisc::micropython::{Export, Module};
/// use ferisc::prelude::*;
///
/// #[program(set_count = 1)]
/// fn blink() {
///     loop {
///         set(pins, 1).delay(9);
///         set(pins, 0).delay(9);
///     }
/// }
///
/// let blink = Export::new("blink", "a square wave, 20 steps", blink());
/// let python = Module::new(vec![blink]).to_string();
/// assert!(python.contains("blink = Program("));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    /// Arrival Usage: written in order.
    exports: Vec<Export>,
}

impl Module {
    pub fn new(exports: Vec<Export>) -> Self {
        Module { exports }
    }

    /// The programs of `host/programs.py`.
    pub fn standard() -> Self {
        Module::new(vec![
            Export::new(
                "uart_tx",
                "uart::tx(8): 8N1, 8 steps per bit. out = set = TX; run SET_PINS_1 first.",
                uart::tx(8),
            ),
            Export::new(
                "uart_rx",
                "uart::rx(8, 0): 8N1, 8 steps per bit. in_ = jmp = RX; the byte is word >> 24.\nIRQ flag 0 is a framing error.",
                uart::rx(8, 0),
            ),
            Export::new(
                "spi_master",
                "spi::master(2, 2, 8): mode 0, 4 steps per bit. out = MOSI, side = SCK, in_ = MISO.\nSend byte << 24, receive the byte.",
                spi::master(2, 2, 8),
            ),
            Export::new(
                "i2c_controller",
                "i2c::controller(2): 100 kHz with 1 MHz steps. set = in_ = SDA (GPIO 0 to 7), SCL is\nthe next GPIO; run SET_PINS_0 and SET_PINDIRS_0 first. Words: i2c::word in the crate.",
                i2c::controller(2),
            ),
            Export::new(
                "onewire_controller",
                "onewire::controller(): 1 MHz steps. set = out = in_ = the bus (GPIO 0 to 7); run\nSET_PINS_0 and SET_PINDIRS_0 first. Words: onewire::reset and onewire::byte in the crate.",
                onewire::controller(),
            ),
            Export::new(
                "ws2812_tx",
                "ws2812::tx(3, 4, 3): 8 MHz steps. side = the data line. One LED per word:\ngreen << 24 | red << 16 | blue << 8.",
                ws2812::tx(3, 4, 3),
            ),
            Export::new(
                "dmx512_tx",
                "dmx512::tx(): 1 MHz steps. out = set = TX; run SET_PINS_1 first. Send the number of\nslots - 1, then the slots, start code first.",
                dmx512::tx(),
            ),
            Export::new(
                "nec_rx",
                "nec::rx(): 128000 / 9 = 14222 Hz steps. in_ = jmp = the receiver's output. One word\nper frame: address, its inverse, command, its inverse, from bit 0.",
                nec::rx(),
            ),
            Export::new(
                "quadrature_counter",
                "quadrature::counter(): full speed (60 MHz steps). in_ = A, B is the next GPIO. Send\nany word, receive the position + 0x80000000.",
                quadrature::counter(),
            ),
            Export::new(
                "can_tx",
                "can::tx(): 10 steps per bit. out = set = TX, in_ = RX. Words: can.rs in the crate.",
                can::tx(),
            ),
            Export::new(
                "can_rx",
                "can::rx(1): 10 steps per bit. in_ = RX, out = set = TX. IRQ flag 1 is a CRC error.",
                can::rx(1),
            ),
            Export::new(
                "stamp_edges",
                "timed::stamp_edges(): CLKDIV 0. in_ = the pin. One word per edge, the shared clock\nwhen it was seen: rising, falling, rising, ...",
                timed::stamp_edges(),
            ),
            Export::new(
                "pulse_at",
                "timed::pulse_at(3): CLKDIV 0. set = the pin; run SET_PINDIRS_1 first. Send a time\n(Ferisc.now() + n): a 3-cycle pulse then.",
                timed::pulse_at(3),
            ),
            Export::new(
                "pins_at",
                "timed::pins_at(4): CLKDIV 0. out = the first of 4 pins; run SET_PINDIRS for them.\nSend a time, then the values the pins take at that time.",
                timed::pins_at(4),
            ),
            Export::new(
                "uart_tx_at",
                "timed::uart_tx_at(8): 8N1, 8 steps per bit. out = set = TX; run SET_PINS_1 first.\nSend a time, then the byte that starts at that time (within one step).",
                timed::uart_tx_at(8),
            ),
        ])
    }

    /// The programs of `host/listeners.py`: the passive ones that
    /// `host/identify.py` loads to find out what an unknown bus is. Where a
    /// program names a GPIO by its offset from the IN base, the offset is a
    /// placeholder (1, 2) that the host replaces (`ferisc.Program.wired`).
    pub fn listeners() -> Self {
        Module::new(vec![
            Export::new(
                "changes",
                "listen::changes(): full speed. in_ = the first of 8 GPIOs.",
                listen::changes(),
            ),
            Export::new("relay_0", "listen::relay(0): full speed.", listen::relay(0)),
            Export::new("relay_1", "listen::relay(1)", listen::relay(1)),
            Export::new("relay_2", "listen::relay(2)", listen::relay(2)),
            Export::new(
                "levels",
                "pulse::levels(): in_ = jmp = the line.",
                pulse::levels(),
            ),
            Export::new(
                "period",
                "pulse::period(): in_ = jmp = the line.",
                pulse::period(),
            ),
            Export::new(
                "uart_8",
                "listen::uart(8, 0): 8 steps per bit. in_ = jmp = the line.",
                listen::uart(8, 0),
            ),
            Export::new("uart_9", "listen::uart(9, 0)", listen::uart(9, 0)),
            Export::new(
                "i2c",
                "listen::i2c(1, 0): full speed. in_ = SDA; SCL is offset 1.",
                listen::i2c(1, 0),
            ),
            Export::new(
                "i2c_monitor",
                "i2c::monitor(0, 1): full speed. in_ = SDA, jmp = SCL.",
                i2c::monitor(0, 1),
            ),
            Export::new(
                "spi_rise",
                "listen::spi(true, 1, 2): full speed. in_ = data, jmp = CS; SCK is offset 1, CS offset 2.",
                listen::spi(true, 1, 2),
            ),
            Export::new(
                "spi_fall",
                "listen::spi(false, 1, 2)",
                listen::spi(false, 1, 2),
            ),
            Export::new(
                "spi_frames_low",
                "listen::spi_frames(false): CPOL 0, full speed. in_ = SCK, jmp = CS.",
                listen::spi_frames(false),
            ),
            Export::new(
                "spi_frames_high",
                "listen::spi_frames(true): CPOL 1",
                listen::spi_frames(true),
            ),
            Export::new(
                "onewire",
                "listen::onewire(): 4 MHz steps. in_ = jmp = the bus.",
                listen::onewire(),
            ),
            Export::new(
                "can",
                "listen::can(0): 10 steps per bit, state machine 0. in_ = RX.",
                listen::can(0),
            ),
            Export::new(
                "ps2",
                "ps2::rx(): 250 kHz steps. in_ = DATA; CLK is offset 1.",
                ps2::rx(),
            ),
            Export::new(
                "nec",
                "nec::rx(): 128000 / 9 Hz steps. in_ = jmp = the receiver's output.",
                nec::rx(),
            ),
            Export::new(
                "usb_rx",
                "usb::rx(10, 2): 15 MHz steps. in_ = D-. IRQ flag 2 is the end of packet.",
                usb::rx(10, 2),
            ),
            Export::new(
                "usb_eop",
                "usb::half_duplex(10, 3, 2): 15 MHz steps, TX FIFO left empty. in_ = the lower GPIO of\nthe pair; D- is offset 0.",
                usb::half_duplex(10, 3, 2),
            ),
        ])
    }
}

impl fmt::Display for Module {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "from ferisc import Program")?;
        self.exports
            .iter()
            .try_for_each(|export| write!(f, "\n{export}"))
    }
}
