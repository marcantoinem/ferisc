//! Example setups for the simulator, built from the programs of
//! `ferisc::programs` (their listings, so the page shows real code), with
//! the pins of each state machine, the pads around the chip and what the
//! host queues before enabling. The page loads them like the tests in
//! `tests/` do: load, configure, `EXEC` the start-up instructions, queue
//! the TX words, enable.

use serde_json::{Value, json};
use ferisc::Program;
use ferisc::config::Pins;
use ferisc::programs::{dmx512, ethernet, i2c, nec, ps2, quadrature, spi, uart, ws2812};

const UART_RS: &str = include_str!("../../../crates/ferisc/src/programs/uart.rs");
const SPI_RS: &str = include_str!("../../../crates/ferisc/src/programs/spi.rs");
const WS2812_RS: &str = include_str!("../../../crates/ferisc/src/programs/ws2812.rs");
const I2C_RS: &str = include_str!("../../../crates/ferisc/src/programs/i2c.rs");
const PS2_RS: &str = include_str!("../../../crates/ferisc/src/programs/ps2.rs");
const NEC_RS: &str = include_str!("../../../crates/ferisc/src/programs/nec.rs");
const DMX512_RS: &str = include_str!("../../../crates/ferisc/src/programs/dmx512.rs");
const ETHERNET_RS: &str = include_str!("../../../crates/ferisc/src/programs/ethernet.rs");

struct Sm {
    sm: u8,
    title: &'static str,
    /// "asm" or "rust".
    lang: &'static str,
    /// Assembler text, or Rust source with `#[program]` functions.
    program: String,
    /// For Rust: the program to build, with its arguments.
    call: &'static str,
    clkdiv: u16,
    pins: Pins,
    /// Instructions run through `EXEC` before enabling.
    init: &'static [&'static str],
    /// For Rust: what the macro built from it (the page uses it while the
    /// example is unchanged and no build server is there).
    built: Option<Value>,
}

impl Sm {
    fn new(sm: u8, title: &'static str, program: &Program, clkdiv: u16, pins: Pins) -> Sm {
        Sm {
            sm,
            title,
            lang: "asm",
            program: ferisc::asm::Listing::from_program(program).to_string(),
            call: "",
            clkdiv,
            pins,
            init: &[],
            built: None,
        }
    }

    fn text(sm: u8, title: &'static str, program: &str, clkdiv: u16, pins: Pins) -> Sm {
        Sm {
            sm,
            title,
            lang: "asm",
            program: program.to_string(),
            call: "",
            clkdiv,
            pins,
            init: &[],
            built: None,
        }
    }

    /// A program in Rust: `source` is a file of `#[program]` functions
    /// (those of `ferisc::programs`, as they are in the repository), `call`
    /// the one to build, `built` what the macro built from that call.
    fn rust(sm: u8, title: &'static str, source: &str, call: &'static str, built: &Program, clkdiv: u16, pins: Pins) -> Sm {
        Sm {
            sm,
            title,
            lang: "rust",
            program: source.to_string(),
            call,
            clkdiv,
            pins,
            init: &[],
            built: Some(crate::built(built, clkdiv, pins)),
        }
    }

    fn init(mut self, init: &'static [&'static str]) -> Sm {
        self.init = init;
        self
    }

    fn json(&self) -> Value {
        let p = self.pins;
        json!({
            "sm": self.sm, "title": self.title, "lang": self.lang, "program": self.program,
            "call": self.call, "clkdiv": self.clkdiv, "init": self.init, "built": self.built,
            "pins": {"out_base": p.out_base, "set_base": p.set_base, "side_base": p.side_base,
                     "in_base": p.in_base, "jmp_pin": p.jmp_pin},
        })
    }
}

/// What a pad the chip does not drive reads (see web/sim/sim.cpp); the
/// others have a pull-up.
enum Pad {
    /// The level of another GPIO's output.
    Wire(u8, u8),
    /// Open-drain bus number `bus` with a pull-up: low when any pad of the
    /// bus is driven low.
    Bus(u8, u8),
    /// Square wave: `half` cycles high, `half` low, `phase` cycles late.
    Clock(u8, u32, u32),
    /// Tied low.
    Low(u8),
}

impl Pad {
    fn json(&self) -> Value {
        let (gpio, mode, source, half, phase) = match *self {
            Pad::Wire(g, s) => (g, "wire", s, 0, 0),
            Pad::Bus(g, b) => (g, "bus", b, 0, 0),
            Pad::Clock(g, h, p) => (g, "clock", 0, h, p),
            Pad::Low(g) => (g, "low", 0, 0, 0),
        };
        json!({"gpio": gpio, "mode": mode, "source": source, "half": half, "phase": phase})
    }
}

struct Example {
    id: &'static str,
    title: &'static str,
    about: &'static str,
    sms: Vec<Sm>,
    pads: Vec<Pad>,
    /// Words queued to each state machine's TX FIFO before enabling.
    tx: Vec<(u8, Vec<u32>)>,
    /// Cycles to run after enabling for the example to show its point.
    run: u32,
    /// Waveform rows to show: GPIO numbers, 100 + n for the input pad n.
    rows: Vec<u32>,
}

impl Example {
    fn json(&self) -> Value {
        let (decoders, device, checks) = extras(self.id);
        json!({
            "id": self.id, "title": self.title, "about": self.about,
            "sms": self.sms.iter().map(Sm::json).collect::<Vec<_>>(),
            "pads": self.pads.iter().map(Pad::json).collect::<Vec<_>>(),
            "tx": self.tx.iter().map(|(sm, words)| json!({"sm": sm, "words": words})).collect::<Vec<_>>(),
            "enable": self.sms.iter().fold(0u32, |m, s| m | 1 << s.sm),
            "run": self.run, "rows": self.rows,
            "decoders": decoders.as_array().into_iter().flatten()
                .map(|d| crate::filled(&crate::decode::catalog(), d)).collect::<Vec<_>>(),
            "device_auto": device.is_object(),
            "device": if device.is_object() { crate::filled(&crate::devices::catalog(), &device) } else { device },
            "checks": checks,
            "experiments": experiments(self.id),
        })
    }
}

/// Changes to try on an example, one click each: `set` gives new values
/// by path in the page's state (`device.bit`), `late` makes the program of
/// a state machine one step late where a pin moves; `look` says what to
/// look at.
fn experiments(id: &str) -> Value {
    let late = |sm: u8, look: &str| json!({"title": format!("Make SM{sm} one step late"), "late": sm, "look": look});
    match id {
        "four" => json!([
            late(1, "Only SM1's timing check goes red: its low phases are one step longer, out of the WS2812 datasheet's limits (the colours still decode here; a real LED may not). SM0, SM2 and SM3 keep their timing: each state machine has its own program and clock divider, one cannot make another late."),
            {"title": "EEPROM at another address", "set": {"device.address": 0x51}, "look": "Only SM3's checks go red: nobody acknowledges 0x50, the reads give 0xff and the memory keeps 'ferisc'. The UART, the LEDs and SPI do not notice."},
        ]),
        "uart" => json!([
            late(0, "The timing contract refuses the program before it runs, and names the path where a bit is 9 steps instead of 8. The receiver may still read the bytes: a step is 2 cycles, the UART has margin. The contract does not wait for it to break."),
        ]),
        "uart-rx" => json!([
            {"title": "Sender 1 cycle a bit fast", "set": {"device.bit": 15}, "look": "15 cycles a bit instead of 16, only 6 %, but it adds up: by the stop bit the receiver samples 9 cycles off, past the middle of the bit, and RX FIFO 0 shows other bytes. A UART link takes about 4 % in all."},
            {"title": "Sender 1 cycle a bit slow", "set": {"device.bit": 17}, "look": "17 cycles a bit: the same drift the other way. Some bytes still come through, the rest are misread or lost."},
        ]),
        "ws2812" => json!([
            late(0, "The contract refuses the program, and the timing rules show which pulses leave the datasheet's limits."),
        ]),
        "i2c-eeprom" => json!([
            {"title": "EEPROM at another address", "set": {"device.address": 0x51}, "look": "Nobody acknowledges 0x50: every byte is NACKed (bit 0 of each RX word is 1), the reads give 0xff and the memory keeps 'ferisc'."},
        ]),
        "ethernet-rx" => json!([
            {"title": "One bit flipped on the wire", "set": {"device.data": flipped()}, "look": "The first byte of the frame is 0x04 instead of 0x05, the FCS unchanged: RX FIFO 0 shows the changed word, and the FCS word no longer is the CRC-32 of the frame, as a receiving MAC would find."},
        ]),
        "nec" => json!([
            {"title": "Another button", "set": {"device.command": 0x10}, "look": "The command byte and its inverse change in the RX FIFO word."},
        ]),
        _ => json!([]),
    }
}

/// The test bench of an example (test.rs): what it decodes under its
/// waveforms, the board device that sends when it starts, and what the run
/// should give.
fn extras(id: &str) -> (Value, Value, Value) {
    let frames = |expect: &str| json!({"kind": "frames", "decoder": 0, "expect": expect});
    let rx = |sm: u8, field: &str, expect: &str| json!({"kind": "rx", "sm": sm, "field": field, "expect": expect});
    let timing = |row: i64, expect: &str| json!({"kind": "timing", "row": row, "expect": expect});
    // The loader's check: the program keeps the timing it has as shipped.
    let contract = |sm: u8, program: &ferisc::Program| {
        json!({"kind": "contract", "sm": sm, "expect": crate::contract::text(&ferisc::timing::Timing::from_program(program))})
    };
    match id {
        "counter" => (json!([]), Value::Null, json!([rx(0, "word", "5 12 3")])),
        "four" => (
            json!([
                {"type": "uart", "rx": 8, "bit": 16},
                {"type": "ws2812", "line": 9},
                {"type": "spi", "sck": 10, "mosi": 11, "miso": 112, "mode": "0", "bits": 8},
                {"type": "i2c", "scl": 1, "sda": 0},
            ]),
            json!({"type": "i2c-eeprom", "sda": 0, "scl": 1, "address": 0x50, "data": "'ferisc'"}),
            json!([
                {"kind": "frames", "decoder": 0, "expect": "'hello'"},
                {"kind": "frames", "decoder": 1, "expect": "0x00ff00 0xff0000 0x0000ff"},
                timing(9, "T0H, T1H: high 250ns..950ns; T0L, T1L: low 300ns..1us"),
                {"kind": "frames", "decoder": 2, "expect": "0xa5 0x3c 0x81"},
                {"kind": "frames", "decoder": 3, "expect": "0xa0 0 'H' 0xa0 0 0xa1 'He'"},
                rx(2, "low", "0xa5 0x3c 0x81"),
                {"kind": "memory", "expect": "'Herisc'"},
            ]),
        ),
        "uart" => (
            json!([{"type": "uart", "rx": 8, "bit": 16}]),
            Value::Null,
            json!([frames("'ferisc!' 10"), rx(1, "top", "'ferisc!' 10"), contract(0, &uart::tx(8))]),
        ),
        "spi" => (
            json!([{"type": "spi", "sck": 8, "mosi": 9, "miso": 110, "mode": "0", "bits": 8}]),
            Value::Null,
            json!([frames("0xa5 0x3c 0x81"), rx(0, "low", "0xa5 0x3c 0x81")]),
        ),
        "i2c" => (
            json!([{"type": "i2c", "scl": 1, "sda": 0}]),
            Value::Null,
            // The address byte with its write bit, then the data; the target's RX has the data.
            json!([frames("0x84 0x10 0xa5"), rx(1, "word", "0x10 0xa5")]),
        ),
        "i2c-eeprom" => (
            json!([{"type": "i2c", "scl": 1, "sda": 0}]),
            json!({"type": "i2c-eeprom", "sda": 0, "scl": 1, "address": 0x50, "data": "'ferisc'"}),
            json!([
                frames("0xa0 0 'H' 0xa0 0 0xa1 'He'"),
                // The byte and the ACK bit: written bytes acknowledged by the EEPROM,
                // read ones by the controller, but the last.
                rx(0, "word", "0x140 0 0x90 0x140 0 0x142 0x90 0xcb"),
                {"kind": "memory", "expect": "'Herisc'"},
            ]),
        ),
        "ws2812" => (
            json!([{"type": "ws2812", "line": 8}]),
            Value::Null,
            // The datasheet's timing (WS2812B: T0H 0.4 us, T1H 0.8 us, T0L 0.85 us,
            // T1L 0.45 us, each ± 150 ns; a bit 1.25 us ± 600 ns), every bit.
            json!([
                frames("0x00ff00 0xff0000 0x0000ff"),
                timing(8, "T0H, T1H: high 250ns..950ns; T0L, T1L: low 300ns..1us; bit: period = 1.25us ± 600ns"),
                contract(0, &ws2812::tx(3, 4, 3)),
            ]),
        ),
        "uart-rx" => (
            json!([{"type": "uart", "rx": 108, "bit": 16}]),
            json!({"type": "uart", "pin": 8, "bit": 16, "data": "'hi ferisc'"}),
            json!([rx(0, "top", "'hi ferisc'")]),
        ),
        "ps2" => (
            json!([{"type": "ps2", "data": 108, "clock": 109}]),
            json!({"type": "ps2", "data": 8, "clock": 9, "bytes": "0x1c"}),
            // 11 bits: start, the byte from bit 1, odd parity, stop
            json!([frames("0x1c"), rx(0, "word", "0x438")]),
        ),
        "nec" => (
            json!([]),
            json!({"type": "nec", "pin": 8, "unit": 400}),
            // address, ~address, command, ~command from bit 0
            json!([rx(0, "word", "0xf708fb04")]),
        ),
        // The break reads as a frame with an error, then the start code and the slots.
        // The break is the longest low; a bit is 4 us (250 kbit/s).
        "dmx512" => (
            json!([{"type": "uart", "rx": 8, "bit": 240}]),
            Value::Null,
            json!([frames("0 0 0xff 0x80 0x10 1"), timing(8, "break: longest low >= 88us; bit: shortest low = 4us ± 2%; shortest high >= 4us")]),
        ),
        "blink" => {
            // No protocol to decode: the pin against a reference waveform,
            // high 123 cycles after the start, then 128 cycles a level.
            let reference: Vec<String> = (0..16).map(|i| format!("{} {}", 1 - i % 2, if i == 0 { 123 } else { 128 })).collect();
            (json!([]), Value::Null, json!([{"kind": "wave", "row": 8, "expect": reference.join(", ")}]))
        }
        "ethernet" | "ethernet-rx" => {
            // No Ethernet decoder or device: the generic ones read and send
            // a line as Manchester bytes, so the frame is checked, and
            // given, as it is on the wire.
            let frame = ethernet_frame();
            let fcs = crc32(&frame).to_le_bytes();
            let wire = wire(&frame, u32::from_le_bytes(fcs));
            // RX: the frame and its FCS, the bits left over (the
            // transmitter ends with a pulse, the device does not), the count.
            let (line, sm, pin, left) = if id == "ethernet" { (8, 1, Value::Null, "0x80000000") } else { (112, 0, json!(12), "0") };
            let mut back: Vec<String> = le_words(&frame).iter().chain(&[u32::from_le_bytes(fcs)]).map(|w| format!("{w:#010x}")).collect();
            back.extend([left.to_string(), (8 * (frame.len() + 4)).to_string()]);
            let device = match pin {
                Value::Null => Value::Null,
                pin => json!({"type": "line", "pin": pin, "bit": 6, "code": "manchester", "bits": 8, "order": "lsb first", "idle": "low", "data": wire}),
            };
            (
                json!([{"type": "line", "line": line, "bit": 6, "code": "manchester", "bits": 8, "order": "lsb first"}]),
                device,
                json!([frames(&wire), rx(sm, "word", &back.join(" "))]),
            )
        }
        _ => (json!([]), Value::Null, json!([])),
    }
}

const BLINK: &str = include_str!("blink.rs");

const COUNTER: &str = "\
; Counter, in assembler (the other examples are in Rust or listings): the host writes a number N to the TX FIFO, the program counts
; X from N down to 0, showing the low 4 bits of X on GPIO 8 to 11, then
; pushes N back to the RX FIFO as an acknowledgement.
.out_count 4
.wrap_target
    pull                ; wait for a word from the host: OSR = N
    mov x, osr          ; X = N
    mov isr, osr        ; keep N to send back
loop:
    mov pins, x [7]     ; OUT pins = X (low 4 bits)
    jmp x-- loop        ; jump while X != 0, then X = X - 1
    mov pins, x         ; X is 0 here
    push                ; RX FIFO <- ISR = N
.wrap
";

fn pins(out_base: u8, set_base: u8, side_base: u8, in_base: u8, jmp_pin: u8) -> Pins {
    Pins {
        out_base,
        set_base,
        side_base,
        in_base,
        jmp_pin,
    }
}

/// Little-endian words of a byte string, as the Ethernet programs take it.
fn le_words(bytes: &[u8]) -> Vec<u32> {
    bytes
        .chunks(4)
        .map(|c| c.iter().enumerate().fold(0, |w, (i, &b)| w | u32::from(b) << (8 * i)))
        .collect()
}

/// The frame of the Ethernet example.
fn ethernet_frame() -> Vec<u8> {
    (0..16u8).map(|i| i.wrapping_mul(37).wrapping_add(5)).collect()
}

/// The bytes of the Ethernet example on the wire: preamble, start of frame,
/// the frame, its FCS.
fn wire(frame: &[u8], fcs: u32) -> String {
    let bytes: Vec<String> = [0x55; 7].iter().chain(&[0xd5]).chain(frame).chain(&fcs.to_le_bytes()).map(|b| format!("{b:#04x}")).collect();
    bytes.join(" ")
}

/// The Ethernet frame with one bit flipped after its FCS was computed.
fn flipped() -> String {
    let mut frame = ethernet_frame();
    let fcs = crc32(&frame);
    frame[0] ^= 1;
    wire(&frame, fcs)
}

/// The CRC-32 of Ethernet.
fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0u32, |crc, &b| (0..8).fold(crc ^ u32::from(b), |c, _| if c & 1 == 1 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 }))
}

fn examples() -> Vec<Example> {
    let frame = ethernet_frame();
    let mut eth_tx = vec![8 * frame.len() as u32 - 1];
    eth_tx.extend(le_words(&frame));

    vec![
        Example {
            id: "four",
            title: "Four protocols at once",
            about: "All four state machines at work on one chip, each with its own program and clock: SM0 sends 'hello' as a UART on GPIO 8, SM1 lights three WS2812 LEDs on GPIO 9, SM2 is an SPI master on GPIO 10 and 11 (MISO wired to MOSI), SM3 writes and reads an EEPROM over I2C on GPIO 0 and 1. A decoder reads each line, and each check is one protocol: break one program and only its check goes red.",
            sms: vec![
                Sm::rust(0, "uart::tx", UART_RS, "tx(8)", &uart::tx(8), 1, pins(8, 8, 0, 0, 0)).init(&["set pins, 1"]),
                Sm::rust(1, "ws2812::tx", WS2812_RS, "tx(3, 4, 3)", &ws2812::tx(3, 4, 3), 7, pins(0, 0, 9, 0, 0)),
                Sm::rust(2, "spi::master", SPI_RS, "master(2, 2, 8)", &spi::master(2, 2, 8), 1, pins(11, 0, 10, 12, 0)),
                Sm::rust(3, "i2c::controller", I2C_RS, "controller(4)", &i2c::controller(4), 4, pins(0, 0, 0, 0, 0))
                    .init(&["set pins, 0", "set pindirs, 0"]),
            ],
            pads: vec![Pad::Wire(12, 11), Pad::Bus(0, 0), Pad::Bus(1, 1)],
            tx: vec![
                (0, b"hello".iter().map(|&b| u32::from(b)).collect()),
                (1, vec![ws2812::rgb(255, 0, 0), ws2812::rgb(0, 255, 0), ws2812::rgb(0, 0, 255)]),
                (2, vec![0xA5 << 24, 0x3C << 24, 0x81 << 24]),
                (
                    3,
                    vec![
                        i2c::write(true, 0x50 << 1, false),
                        i2c::write(false, 0x00, false),
                        i2c::write(false, b'H', true),
                        i2c::write(true, 0x50 << 1, false),
                        i2c::write(false, 0x00, false),
                        i2c::write(true, 0x50 << 1 | 1, false),
                        i2c::read(false, false),
                        i2c::read(true, true),
                    ],
                ),
            ],
            run: 10000,
            rows: vec![8, 9, 10, 11, 0, 1],
        },
        Example {
            id: "blink",
            title: "Blink (first program)",
            about: "One state machine toggles GPIO 8. Edit the call (blink(8)) or CLKDIV: the waveform follows, and the check, a reference waveform of GPIO 8, says where the pin left it. Accept takes the new waveform as the reference.",
            sms: vec![Sm {
                sm: 0,
                title: "blink",
                lang: "rust",
                program: BLINK.to_string(),
                call: "blink(32)",
                clkdiv: 3,
                pins: pins(0, 8, 0, 0, 0),
                init: &[],
                built: Some(crate::built(&crate::blink::blink(32), 3, pins(0, 8, 0, 0, 0))),
            }],
            pads: vec![],
            tx: vec![],
            run: 2000,
            rows: vec![8],
        },
        Example {
            id: "counter",
            title: "Counter with the host FIFOs",
            about: "The host queues numbers in the TX FIFO of SM0; the program counts each one down on GPIO 8 to 11 and pushes it back. The check reads them back from RX FIFO 0.",
            sms: vec![Sm::text(0, "counter", COUNTER, 0, pins(8, 0, 0, 0, 0))],
            pads: vec![],
            tx: vec![(0, vec![5, 12, 3])],
            run: 400,
            rows: vec![8, 9, 10, 11],
        },
        Example {
            id: "uart",
            title: "UART loopback (uart::tx -> uart::rx)",
            about: "SM0 sends 8N1 bytes on GPIO 8 (uo[0]); the board wires it to input GPIO 8 (ui[3]), where SM1 receives them. 16 cycles per bit. Each received byte is in bits 31..24 of an RX FIFO 1 word.",
            sms: vec![
                Sm::rust(0, "uart::tx", UART_RS, "tx(8)", &uart::tx(8), 1, pins(8, 8, 0, 0, 0)).init(&["set pins, 1"]),
                Sm::rust(1, "uart::rx", UART_RS, "rx(8, 4)", &uart::rx(8, 4), 1, pins(0, 0, 0, 8, 8)),
            ],
            pads: vec![Pad::Wire(8, 8)],
            tx: vec![(0, b"ferisc!\n".iter().map(|&b| u32::from(b)).collect())],
            run: 1500,
            rows: vec![8, 108],
        },
        Example {
            id: "uart-rx",
            title: "UART receiver, fed by the board",
            about: "uart::rx on SM0 reads input GPIO 8 at 16 cycles per bit. The test bench's UART sender plays 'hi ferisc' on GPIO 8 when the run starts; each byte arrives in bits 31..24 of an RX FIFO 0 word, and the UART decoder shows the line.",
            sms: vec![Sm::rust(0, "uart::rx", UART_RS, "rx(8, 4)", &uart::rx(8, 4), 1, pins(0, 0, 0, 8, 8))],
            pads: vec![],
            tx: vec![],
            run: 2000,
            rows: vec![108],
        },
        Example {
            id: "spi",
            title: "SPI master with MOSI looped to MISO",
            about: "spi::master on SM0: SCK on GPIO 8 (side-set), MOSI on GPIO 9, MISO read on input GPIO 10, wired to MOSI. Frames of 8 bits go at the top of TX words and come back at the bottom of RX FIFO 0 words.",
            sms: vec![Sm::rust(0, "spi::master", SPI_RS, "master(2, 2, 8)", &spi::master(2, 2, 8), 1, pins(9, 0, 8, 10, 0))],
            pads: vec![Pad::Wire(10, 9)],
            tx: vec![(0, vec![0xA5 << 24, 0x3C << 24, 0x81 << 24])],
            run: 300,
            rows: vec![8, 9, 110],
        },
        Example {
            id: "ws2812",
            title: "WS2812 LEDs (NeoPixel)",
            about: "ws2812::tx on SM0, data on GPIO 8, CLKDIV 7: a 1.33 us bit, 0.40 us high for a 0, 0.93 us for a 1. Three LEDs: red, green, blue. The timing check holds every bit to the datasheet's limits: make the program faster or slower and it says which bit leaves them.",
            sms: vec![Sm::rust(0, "ws2812::tx", WS2812_RS, "tx(3, 4, 3)", &ws2812::tx(3, 4, 3), 7, pins(0, 0, 8, 0, 0))],
            pads: vec![],
            tx: vec![(0, vec![ws2812::rgb(255, 0, 0), ws2812::rgb(0, 255, 0), ws2812::rgb(0, 0, 255)])],
            run: 6000,
            rows: vec![8],
        },
        Example {
            id: "ps2",
            title: "PS/2 keyboard receiver",
            about: "ps2::rx on SM0: DATA on input GPIO 8, CLK on GPIO 9, CLKDIV 239 (4 us steps). The test bench's keyboard sends scan code 0x1C (A pressed) when the run starts; the frame lands in RX FIFO 0 as 11 bits: start, the byte from bit 1, parity, stop.",
            sms: vec![Sm::rust(0, "ps2::rx", PS2_RS, "rx()", &ps2::rx(), 239, pins(0, 0, 0, 8, 0))],
            pads: vec![],
            tx: vec![],
            run: 70000,
            rows: vec![108, 109],
        },
        Example {
            id: "nec",
            title: "NEC infrared remote receiver",
            about: "nec::rx on SM0 reads an IR receiver's output on input GPIO 8 (low during a burst). Time is scaled down 84 times so a frame takes 0.1 s to simulate, not 8 s: CLKDIV 49 and a 400-cycle unit instead of 4218 and 562.5 us. The test bench's remote sends a frame when the run starts; RX FIFO 0 gets address, ~address, command, ~command from bit 0.",
            sms: vec![Sm::rust(0, "nec::rx", NEC_RS, "rx()", &nec::rx(), 49, pins(0, 0, 0, 8, 8))],
            pads: vec![],
            tx: vec![],
            run: 60000,
            rows: vec![108],
        },
        Example {
            id: "dmx512",
            title: "DMX512 lighting controller",
            about: "dmx512::tx on SM0 sends packets on GPIO 8 at 250 kbit/s (CLKDIV 59, 1 us steps): a break, a mark after break, the start code, then the slots, 8N2. The host queues the slot count minus one, then the slots. The UART decoder reads the slots; the break shows as a frame with no stop bit.",
            sms: vec![Sm::rust(0, "dmx512::tx", DMX512_RS, "tx()", &dmx512::tx(), 59, pins(8, 8, 0, 0, 0)).init(&["set pins, 1"])],
            pads: vec![],
            tx: vec![(0, vec![4, 0x00, 0xFF, 0x80, 0x10, 0x01])],
            run: 25000,
            rows: vec![8],
        },
        Example {
            id: "i2c",
            title: "I2C controller and target on one chip",
            about: "SM0 is a controller on GPIO 0 (SDA) and 1 (SCL); SM1 is a target at address 0x42 on GPIO 2 and 3, with the START/STOP monitor on SM3. The board joins 0 with 2 and 1 with 3 as open-drain lines with pull-ups. The controller writes 0x10 and 0xA5 to 0x42: RX FIFO 0 gets one word per byte (bit 0 = ACK, 0 when acknowledged), RX FIFO 1 the bytes.",
            sms: vec![
                Sm::rust(0, "i2c::controller", I2C_RS, "controller(4)", &i2c::controller(4), 4, pins(0, 0, 0, 0, 0))
                    .init(&["set pins, 0", "set pindirs, 0"]),
                Sm::rust(1, "i2c::target", I2C_RS, "target(0x42, 0)", &i2c::target(0x42, 0), 0, pins(2, 2, 0, 2, 2))
                    .init(&["set pins, 0", "set pindirs, 0"]),
                Sm::rust(3, "i2c::monitor", I2C_RS, "monitor(0, 2)", &i2c::monitor(0, 2), 0, pins(0, 0, 0, 2, 3)),
            ],
            pads: vec![Pad::Bus(0, 0), Pad::Bus(2, 0), Pad::Bus(1, 1), Pad::Bus(3, 1)],
            tx: vec![(
                0,
                vec![
                    i2c::write(true, 0x42 << 1, false),
                    i2c::write(false, 0x10, false),
                    i2c::write(false, 0xA5, true),
                ],
            )],
            run: 4000,
            rows: vec![0, 1],
        },
        Example {
            id: "i2c-eeprom",
            title: "I2C controller and an EEPROM on the board",
            about: "i2c::controller on SM0, SDA on GPIO 0 and SCL on GPIO 1, both open-drain lines with pull-ups. The board has a 24C02 EEPROM at address 0x50 on them, a model that answers: it acknowledges, stores what is written and sends what is read, holding SDA low as a real one does. The host writes 'H' at address 0, then reads 2 bytes from address 0 after a repeated START. RX FIFO 0 gets one word per byte, the nine SDA levels: the byte, then the ACK (0 when acknowledged). The memory check is the EEPROM's content after the run.",
            sms: vec![
                Sm::rust(0, "i2c::controller", I2C_RS, "controller(4)", &i2c::controller(4), 4, pins(0, 0, 0, 0, 0))
                    .init(&["set pins, 0", "set pindirs, 0"]),
            ],
            pads: vec![Pad::Bus(0, 0), Pad::Bus(1, 1)],
            tx: vec![(
                0,
                vec![
                    i2c::write(true, 0x50 << 1, false),
                    i2c::write(false, 0x00, false),
                    i2c::write(false, b'H', true),
                    i2c::write(true, 0x50 << 1, false),
                    i2c::write(false, 0x00, false),
                    i2c::write(true, 0x50 << 1 | 1, false),
                    i2c::read(false, false),
                    i2c::read(true, true),
                ],
            )],
            run: 10000,
            rows: vec![0, 1],
        },
        Example {
            id: "ethernet",
            title: "10BASE-T Ethernet, transmitter to receiver",
            about: "ethernet::tx on SM0 drives TD+ and TD- on GPIO 8 and 9 (Manchester, 10 Mbit/s at 60 MHz: 6 cycles per bit). The board wires TD+ to input GPIO 12, the receiver's comparator, read by ethernet::rx on SM1. The host queues the bit count minus one, then a 16-byte frame; RX FIFO 1 returns the frame, its CRC-32, then the bit count. There is no Ethernet decoder: the Bits decoder reads TD+ as Manchester bytes, so the first check is the frame as it is on the wire, preamble and CRC included.",
            sms: vec![
                Sm::new(0, "ethernet::tx (listing)", &ethernet::tx(), 0, pins(8, 8, 0, 0, 0)),
                Sm::rust(1, "ethernet::rx", ETHERNET_RS, "rx(1, 0)", &ethernet::rx(1, 0), 0, pins(0, 0, 0, 12, 0)),
            ],
            pads: vec![Pad::Wire(12, 8)],
            tx: vec![(0, eth_tx)],
            run: 2500,
            rows: vec![8, 9, 112],
        },
        Example {
            id: "ethernet-rx",
            title: "10BASE-T receiver, fed by the board",
            about: "ethernet::rx alone on SM0, on input GPIO 12. There is no transmitter and no Ethernet device: the Bits device plays the frame as Manchester bytes, 6 cycles per bit, with the preamble, the start of frame and the CRC-32 typed in as words. RX FIFO 0 returns the frame, its CRC, then the bit count. A receiver for a protocol the simulator does not know is tested this way: its bits in a line code as the stimulus, the words it must give as the check.",
            sms: vec![Sm::rust(0, "ethernet::rx", ETHERNET_RS, "rx(0, 0)", &ethernet::rx(0, 0), 0, pins(0, 0, 0, 12, 0))],
            pads: vec![Pad::Low(12)],
            tx: vec![],
            run: 2500,
            rows: vec![112],
        },
        Example {
            id: "quadrature",
            title: "Quadrature encoder counter",
            about: "quadrature::counter on SM0 reads A on input GPIO 8 and B on GPIO 9, driven here by two square waves a quarter period apart (A leads B: forward). Each word the host queues returns the count, offset by 2^31. Queue more words from the host console (tx 0 0) to read it again.",
            sms: vec![Sm::new(0, "quadrature::counter (listing)", &quadrature::counter(), 0, pins(0, 0, 0, 8, 0))],
            pads: vec![Pad::Clock(8, 80, 0), Pad::Clock(9, 80, 40)],
            tx: vec![(0, vec![0])],
            run: 3000,
            rows: vec![108, 109],
        },
    ]
}

#[cfg(test)]
#[test]
fn rust_examples_build_like_the_macro() {
    // Sm::rust compares each Rust example with the macro's program.
    let _ = all();
}

pub fn all() -> Value {
    examples().iter().map(Example::json).collect()
}
