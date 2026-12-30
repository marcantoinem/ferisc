//! The held-out round (heldout/README.md): protocols drawn from a sealed
//! pool after the RTL freeze, written with no RTL change, each judged by
//! sigrok's decoder for it (see tests/sigrok.rs for the method).

use ferisc::config::Pins;
use ferisc::{instr, programs};
use ferisc_harness::{Harness, Probe, Reg, Sigrok, SmSetup};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn sdq() -> TestResult {
    use programs::sdq;
    let bytes = [0xCCu8, 0x33, 0x00, 0xFF, 0xA5, 0x5A];
    let program = sdq::tx(24);
    Harness::with_chip(|mut h| {
        h.load(&program);
        // One clock a step, 24 a bit: 98,425 bit/s is 2,362,200 samples/s.
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 1)));
        let line = h.capture(vec![Probe::output(0)]);
        h.enable(1);
        h.ticks(100);
        for i in sdq::break_instructions() {
            h.exec(0, i);
            h.ticks(40);
        }
        h.ticks(100);
        for &b in &bytes {
            h.write(Reg::txf(0), u32::from(b));
        }
        h.ticks(bytes.len() * 8 * 24 + 200);
        let got = Sigrok::decode("sdq", &line.borrow(), 2_362_200, "sdq:sdq=0", "sdq=byte:break");
        let mut expected = vec!["Break".to_string()];
        expected.extend(bytes.iter().map(|b| format!("Byte: 0x{b:02x}")));
        assert_eq!(got, expected);
    })
}

#[test]
fn caliper() -> TestResult {
    use programs::caliper;
    let readings = [(1234, false), (-567, false), (0, false), (32000, false), (2500, true)];
    let program = caliper::tx(16, 16);
    Harness::with_chip(|mut h| {
        h.load(&program);
        // One clock a step, 32 a bit: a 93.75 kHz clock at 3 Msamples/s.
        let pins = Pins { side_base: 8, out_base: 9, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 0, pins });
        h.enable(1);
        h.ticks(100);
        let lines = h.capture(vec![Probe::output(0), Probe::output(1)]);
        h.ticks(4000);
        for &(v, inch) in &readings {
            h.write(Reg::txf(0), caliper::reading(v, inch));
            // A reading, then more than the 1 ms packet timeout.
            h.ticks(24 * 32 + 4000);
        }
        let got = Sigrok::decode("caliper", &lines.borrow(), 3_000_000, "caliper:clk=0:data=1:timeout_ms=1", "caliper=measurement:warning");
        // The decoder prints Python floats; no warning.
        assert_eq!(got, ["12.34mm", "-5.67mm", "0.0mm", "320.0mm", "1.25in"]);
    })
}

#[test]
fn graycode() -> TestResult {
    use programs::{graycode, parallel};
    // Two turns forward of a 4-bit (16-position) encoder, then one back
    // (`graycode::words` takes the positions modulo 16).
    let positions: Vec<u32> = (0..=32).chain((16..32).rev()).collect();
    let program = parallel::out(4, 32);
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 7, pins: Pins { out_base: 8, ..Pins::default() } });
        let lines = h.capture((0..4).map(Probe::output).collect());
        h.feed(0, &graycode::words(4, &positions), |_| {});
        h.enable(1);
        h.ticks(positions.len() * 8 * 32 + 1000);
        let got = Sigrok::decode("graycode", &lines.borrow(), 1_000_000, "graycode:d0=0:d1=1:d2=2:d3=3:edges=16", "graycode=count:turn");
        // The decoder counts every step (a position is annotated when it
        // ends, so the last one is not) and numbers the full turns forward.
        let (turns, counts): (Vec<String>, Vec<String>) = got.into_iter().partition(|t| t.starts_with('+'));
        let expected: Vec<String> = positions[..positions.len() - 1].iter().map(u32::to_string).collect();
        assert_eq!(counts, expected);
        assert_eq!(turns, ["+0", "+1", "+2"]);
    })
}

#[test]
fn pjdl() -> TestResult {
    use programs::pjdl;
    let frames: [&[u8]; 2] = [&[0x2A, 0x05, 0x48, 0x69, 0x00], &[0x01, 0xFF, 0x80]];
    let program = pjdl::tx();
    Harness::with_chip(|mut h| {
        h.load(&program);
        // 4 clocks a step: a step is 4 us at 1 Msample/s.
        h.configure(0, &program, SmSetup { clkdiv: 3, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
        let line = h.capture(vec![Probe::output(0)]);
        h.enable(1);
        h.ticks(2000);
        for f in frames {
            h.feed(0, &pjdl::frame(f), |_| {});
            h.ticks(20_000);
        }
        let got = Sigrok::decode("pjdl", &line.borrow(), 1_000_000, "pjdl:data=0", "pjdl=frame_bytes:sync_loss:bit_short");
        let expected: Vec<String> =
            frames.iter().map(|f| f.iter().fold("INIT".to_string(), |t, b| format!("{t} {b:02x}"))).collect();
        assert_eq!(got, expected);
    })
}

#[test]
fn avr_pdi() -> TestResult {
    use programs::pdi;
    let mut bytes = vec![pdi::KEY];
    bytes.extend(pdi::NVM_KEY);
    bytes.extend([pdi::stcs(1), 0x59]);
    bytes.extend(pdi::sts(0x0100_01CA, 0x43));
    let program = pdi::programmer(4);
    Harness::with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { side_base: 8, out_base: 9, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 0, pins });
        h.enable(1);
        h.ticks(200);
        let lines = h.capture(vec![Probe::output(0), Probe::output(1)]);
        h.ticks(200);
        let words: Vec<u32> = bytes.iter().map(|&b| pdi::frame(b)).collect();
        h.feed(0, &words, |_| {});
        h.ticks(12 * 8 * 8 + 400);
        let got = Sigrok::decode("avr_pdi", &lines.borrow(), 8_000_000, "avr_pdi:reset=0:data=1", "avr_pdi=cmd-data:parity-err:stop-err");
        // STCS to register 1 is the reset register: 0x59 holds the target in reset.
        assert_eq!(got, ["KEY 0x1289ab45cdd888ff", "STCS reset 0x59", "STS 0x010001ca 0x43"]);
    })
}

#[test]
fn sda2506() -> TestResult {
    use programs::sda2506;
    let program = sda2506::writer(4, 2);
    let commands = [sda2506::write(0x12, 0xA5), sda2506::write(0x7F, 0x00), sda2506::erase(0x40)];
    Harness::with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { side_base: 8, out_base: 9, set_base: 10, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 0, pins });
        h.enable(1);
        h.ticks(100);
        let lines = h.capture(vec![Probe::output(0), Probe::output(1), Probe::output(2)]);
        h.ticks(100);
        for &c in &commands {
            h.write(Reg::txf(0), c);
        }
        h.ticks(3 * (18 * 8 + 32 * 3 + 20) + 200);
        let got = Sigrok::decode("sda2506", &lines.borrow(), 8_000_000, "sda2506:clk=0:d=1:ce=2", "sda2506=cmd:warning");
        assert_eq!(got, ["Write to 12: A5", "Write to 7F: 00", "Erase: 40"]);
    })
}

/// Plays `bursts` through `rfid::field` at 8 clocks a carrier period:
/// 125 kHz at 1 Msample/s.
fn field(name: &str, bursts: &[u32], decoder: &str, annotations: &str) -> Vec<String> {
    use programs::rfid;
    let program = rfid::field(4);
    let mut got = Vec::new();
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { set_base: 8, ..Pins::default() } });
        let line = h.capture(vec![Probe::output(0)]);
        // The field is on (3.2 ms, longer than the decoders' 300 field
        // clocks of write mode exit) before the first command.
        h.write(Reg::txf(0), rfid::burst(400, 1));
        h.enable(1);
        h.feed(0, bursts, |_| {});
        h.ticks(30_000);
        got = Sigrok::decode(name, &line.borrow(), 1_000_000, decoder, annotations);
    })
    .expect("chip");
    got
}

#[test]
fn t55xx() -> TestResult {
    use programs::rfid;
    let bits = rfid::t55xx_write(3, 0xDEAD_BEEF, false);
    let got = field("t55xx", &rfid::t55xx_bursts(&bits, 200), "t55xx:data=0:em4100_decode=off", "t55xx=opcode:lock:data:address");
    assert_eq!(got, ["Opcode: 10", "Lock: 0", "Data: DEADBEEF", "Addr: 3"]);
    Ok(())
}

#[test]
fn em4305() -> TestResult {
    use programs::rfid;
    let bits = rfid::em4305_write(5, 0x1234_5678);
    let got = field("em4305", &rfid::em4305_bursts(&bits, 400), "em4305:data=0:em4100_decode=off", "em4305=opcode:data:address");
    // Row and column parities, as the decoder checks them.
    let parity_ok = "Row parity OK";
    let expected = [
        "Write word", parity_ok, "Addr: 5", "Zero bits", parity_ok, "Data: 78", parity_ok, "Data: 56", parity_ok,
        "Data: 34", parity_ok, "Data: 12", parity_ok, "Column parity OK", "Stop bit",
    ];
    assert_eq!(got, expected);
    Ok(())
}
