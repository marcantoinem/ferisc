//! The held-out round (heldout/README.md): protocols drawn from a sealed
//! pool after the RTL freeze, written with no RTL change, each judged by
//! sigrok's decoder for it (see tests/sigrok.rs for the method).

use ferisc::config::Pins;
use ferisc::{instr, programs};
use ferisc_test::Chip;
use ferisc_test::harness::{Harness, SmSetup, reg};
use marlin::spade::prelude::*;
use std::cell::RefCell;
use std::path::Path;
use std::process::Command;
use std::rc::Rc;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn with_chip(f: impl FnOnce(Harness<'_>)) -> TestResult {
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&ferisc_test::harness::model_config())?;
    f(Harness::new(chip));
    Ok(())
}

fn out_pin(chip: &Chip<'_>, n: u8) -> bool {
    chip.uo_out >> n & 1 == 1
}

/// Queues `words` on TX FIFO `sm`, waiting while it is full; `idle` runs
/// after each word and on every wait.
fn feed(h: &mut Harness<'_>, sm: u8, words: &[u32], mut idle: impl FnMut(&mut Harness<'_>)) {
    for &w in words {
        while h.read(reg::FSTAT) >> (16 + sm) & 1 == 1 {
            h.ticks(20);
            idle(h);
        }
        h.write(reg::txf(sm), w);
        idle(h);
    }
}

type Probe = Box<dyn Fn(&Chip<'_>) -> bool>;

/// Output GPIO `8 + n`.
fn output(n: u8) -> Probe {
    Box::new(move |chip| out_pin(chip, n))
}

/// Records `probes` (sigrok channels 0 up) after every rising edge.
fn capture(h: &mut Harness<'_>, probes: Vec<Probe>) -> Rc<RefCell<Vec<u8>>> {
    let samples = Rc::new(RefCell::new(Vec::new()));
    let sink = samples.clone();
    h.monitor = Some(Box::new(move |chip, _| {
        let byte = probes.iter().enumerate().fold(0u8, |b, (i, p)| b | u8::from(p(chip)) << i);
        sink.borrow_mut().push(byte);
    }));
    samples
}

/// Runs `sigrok-cli` on a capture with the decoder stack `decoders` and
/// returns the text of the annotations `annotations` selects, in order.
fn sigrok(name: &str, samples: &[u8], samplerate: u64, decoders: &str, annotations: &str) -> Vec<String> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("sigrok");
    std::fs::create_dir_all(&dir).expect("capture directory");
    let file = dir.join(format!("{name}.bin"));
    std::fs::write(&file, samples).expect("capture file");
    let input = format!("binary:numchannels=8:samplerate={samplerate}");
    let out = Command::new("sigrok-cli")
        .args(["-I", &input, "-i"])
        .arg(&file)
        .args(["-P", decoders, "-A", annotations])
        .output()
        .expect("sigrok-cli: run the tests in `nix develop .#sim`");
    assert!(out.status.success(), "sigrok-cli: {}", String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8(out.stdout).expect("UTF-8 annotations");
    if std::env::var_os("SIGROK_SHOW").is_some() {
        println!("{name}:\n{text}");
    }
    text.lines().map(|l| l.split_once(": ").map_or(l, |x| x.1).to_string()).collect()
}

#[test]
fn sdq() -> TestResult {
    use programs::sdq;
    let bytes = [0xCCu8, 0x33, 0x00, 0xFF, 0xA5, 0x5A];
    let program = sdq::tx(24);
    with_chip(|mut h| {
        h.load(&program);
        // One clock a step, 24 a bit: 98,425 bit/s is 2,362,200 samples/s.
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
        h.exec(0, instr!(set(pins, 1)));
        let line = capture(&mut h, vec![output(0)]);
        h.enable(1);
        h.ticks(100);
        for i in sdq::break_instructions() {
            h.exec(0, i);
            h.ticks(40);
        }
        h.ticks(100);
        for &b in &bytes {
            h.write(reg::txf(0), u32::from(b));
        }
        h.ticks(bytes.len() * 8 * 24 + 200);
        let got = sigrok("sdq", &line.borrow(), 2_362_200, "sdq:sdq=0", "sdq=byte:break");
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
    with_chip(|mut h| {
        h.load(&program);
        // One clock a step, 32 a bit: a 93.75 kHz clock at 3 Msamples/s.
        let pins = Pins { side_base: 8, out_base: 9, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 0, pins });
        h.enable(1);
        h.ticks(100);
        let lines = capture(&mut h, vec![output(0), output(1)]);
        h.ticks(4000);
        for &(v, inch) in &readings {
            h.write(reg::txf(0), caliper::reading(v, inch));
            // A reading, then more than the 1 ms packet timeout.
            h.ticks(24 * 32 + 4000);
        }
        let got = sigrok("caliper", &lines.borrow(), 3_000_000, "caliper:clk=0:data=1:timeout_ms=1", "caliper=measurement:warning");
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
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 7, pins: Pins { out_base: 8, ..Pins::default() } });
        let lines = capture(&mut h, (0..4).map(output).collect());
        feed(&mut h, 0, &graycode::words(4, &positions), |_| {});
        h.enable(1);
        h.ticks(positions.len() * 8 * 32 + 1000);
        let got = sigrok("graycode", &lines.borrow(), 1_000_000, "graycode:d0=0:d1=1:d2=2:d3=3:edges=16", "graycode=count:turn");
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
    with_chip(|mut h| {
        h.load(&program);
        // 4 clocks a step: a step is 4 us at 1 Msample/s.
        h.configure(0, &program, SmSetup { clkdiv: 3, pins: Pins { out_base: 8, set_base: 8, ..Pins::default() } });
        let line = capture(&mut h, vec![output(0)]);
        h.enable(1);
        h.ticks(2000);
        for f in frames {
            feed(&mut h, 0, &pjdl::frame(f), |_| {});
            h.ticks(20_000);
        }
        let got = sigrok("pjdl", &line.borrow(), 1_000_000, "pjdl:data=0", "pjdl=frame_bytes:sync_loss:bit_short");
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
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { side_base: 8, out_base: 9, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 0, pins });
        h.enable(1);
        h.ticks(200);
        let lines = capture(&mut h, vec![output(0), output(1)]);
        h.ticks(200);
        let words: Vec<u32> = bytes.iter().map(|&b| pdi::frame(b)).collect();
        feed(&mut h, 0, &words, |_| {});
        h.ticks(12 * 8 * 8 + 400);
        let got = sigrok("avr_pdi", &lines.borrow(), 8_000_000, "avr_pdi:reset=0:data=1", "avr_pdi=cmd-data:parity-err:stop-err");
        // STCS to register 1 is the reset register: 0x59 holds the target in reset.
        assert_eq!(got, ["KEY 0x1289ab45cdd888ff", "STCS reset 0x59", "STS 0x010001ca 0x43"]);
    })
}

#[test]
fn sda2506() -> TestResult {
    use programs::sda2506;
    let program = sda2506::writer(4, 2);
    let commands = [sda2506::write(0x12, 0xA5), sda2506::write(0x7F, 0x00), sda2506::erase(0x40)];
    with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { side_base: 8, out_base: 9, set_base: 10, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 0, pins });
        h.enable(1);
        h.ticks(100);
        let lines = capture(&mut h, vec![output(0), output(1), output(2)]);
        h.ticks(100);
        for &c in &commands {
            h.write(reg::txf(0), c);
        }
        h.ticks(3 * (18 * 8 + 32 * 3 + 20) + 200);
        let got = sigrok("sda2506", &lines.borrow(), 8_000_000, "sda2506:clk=0:d=1:ce=2", "sda2506=cmd:warning");
        assert_eq!(got, ["Write to 12: A5", "Write to 7F: 00", "Erase: 40"]);
    })
}

/// Plays `bursts` through `rfid::field` at 8 clocks a carrier period:
/// 125 kHz at 1 Msample/s.
fn field(name: &str, bursts: &[u32], decoder: &str, annotations: &str) -> Vec<String> {
    use programs::rfid;
    let program = rfid::field(4);
    let mut got = Vec::new();
    with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { set_base: 8, ..Pins::default() } });
        let line = capture(&mut h, vec![output(0)]);
        // The field is on (3.2 ms, longer than the decoders' 300 field
        // clocks of write mode exit) before the first command.
        h.write(reg::txf(0), rfid::burst(400, 1));
        h.enable(1);
        feed(&mut h, 0, bursts, |_| {});
        h.ticks(30_000);
        got = sigrok(name, &line.borrow(), 1_000_000, decoder, annotations);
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
