//! Held-out round 3 (heldout/round3/README.md): the judges. Each judge runs
//! a program on the whole chip (state machine 0, alone, at 60 MHz), serves
//! its FIFOs through the SPI port and reads the recorded pins with a sigrok
//! decoder or a device model with timing limits. It returns the verdict
//! instead of panicking, so the same judge scores the reference, its broken
//! copies and the authors' hand-ins.

// The judges are sealed evidence: their leftovers stay as they are.
#![allow(unused_assignments, unused_imports, unused_mut)]

use ferisc::config::Pins;
use ferisc::{instr, programs};
use ferisc_harness::{Chip, Harness, Reg, SmSetup};
use marlin::spade::prelude::*;
use std::cell::RefCell;
use std::path::Path;
use std::process::Command;
use std::rc::Rc;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn with_chip(f: impl FnOnce(Harness<'_>)) -> TestResult {
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let chip = runtime.create_model::<Chip>(&Chip::model_config())?;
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
        // A program that never takes its words must not hang the judge:
        // give up after 50 ms.
        let mut waited = 0;
        while h.read(Reg::FSTAT) >> (16 + sm) & 1 == 1 {
            h.ticks(20);
            idle(h);
            waited += 1;
            if waited > 50 * 60_000 / 20 {
                return;
            }
        }
        h.write(Reg::txf(sm), w);
        idle(h);
    }
}

/// Moves every word of RX FIFO `sm` into `into`.
fn drain(h: &mut Harness<'_>, sm: u8, into: &mut Vec<u32>) {
    while h.read(Reg::FSTAT) >> (8 + sm) & 1 == 0 {
        into.push(h.read(Reg::rxf(sm)));
    }
}

type Probe = Box<dyn Fn(&Chip<'_>) -> bool>;

/// Output GPIO `8 + n`.
fn output(n: u8) -> Probe {
    Box::new(move |chip| out_pin(chip, n))
}

/// Bidirectional GPIO `n` (0 to 7) as seen on the pad: the chip's level
/// when it drives it, else what the device models put on `uio_in`.
fn pad(n: u8) -> Probe {
    Box::new(move |chip| {
        if chip.uio_oe >> n & 1 == 1 {
            chip.uio_out >> n & 1 == 1
        } else {
            chip.uio_in >> n & 1 == 1
        }
    })
}

/// Records `probes` (sigrok channels 0 up, at most 16) after every rising
/// edge.
fn capture(h: &mut Harness<'_>, probes: Vec<Probe>) -> Rc<RefCell<Vec<u16>>> {
    let samples = Rc::new(RefCell::new(Vec::new()));
    let sink = samples.clone();
    h.set_monitor(move |chip, _| {
        let word = probes.iter().enumerate().fold(0u16, |b, (i, p)| b | u16::from(p(chip)) << i);
        sink.borrow_mut().push(word);
    });
    samples
}

/// Runs `sigrok-cli` on a capture with the decoder stack `decoders` and
/// returns the text of the annotations `annotations` selects, in order.
fn sigrok(name: &str, samples: &[u16], samplerate: u64, decoders: &str, annotations: &str) -> Vec<String> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("sigrok");
    std::fs::create_dir_all(&dir).expect("capture directory");
    let file = dir.join(format!("{name}.bin"));
    let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
    std::fs::write(&file, bytes).expect("capture file");
    let input = format!("binary:numchannels=16:samplerate={samplerate}");
    let out = Command::new("sigrok-cli")
        .args(["-I", &input, "-i"])
        .arg(&file)
        .args(["-P", decoders, "-A", annotations])
        .output()
        .expect("sigrok-cli: run the tests in `nix develop .#sim`");
    assert!(out.status.success(), "sigrok-cli: {}", String::from_utf8_lossy(&out.stderr));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!err.contains("Traceback"), "the decoder failed: {err}");
    let text = String::from_utf8(out.stdout).expect("UTF-8 annotations");
    if std::env::var_os("SIGROK_SHOW").is_some() {
        println!("{name}:\n{text}");
    }
    text.lines().map(|l| l.split_once(": ").map_or(l, |x| x.1).to_string()).collect()
}

fn drive(chip: &mut Chip<'_>, n: u8, level: bool) {
    let bit = 1 << (3 + n);
    chip.ui_in = if level { chip.ui_in | bit } else { chip.ui_in & !bit };
}

/// Input GPIO `8 + n`, as the chip sees it.
fn input(n: u8) -> Probe {
    Box::new(move |chip| chip.ui_in >> (3 + n) & 1 == 1)
}

/// What every hand-in gives (heldout/round3/TASKS.md): the program, its
/// pins, the `CLKDIV` register and the instructions to run by `EXEC` first.
struct Entry {
    program: ferisc::Program,
    clkdiv: u32,
    pins: Pins,
    init: Vec<u16>,
}

macro_rules! entry {
    ($m:path) => {{
        use $m as m;
        Entry { program: m::program(), clkdiv: m::CLKDIV, pins: m::pins(), init: m::init() }
    }};
}

/// Loads `entry` on state machine 0 as the task sheets say: configure, the
/// `EXEC` instructions, the `CLKDIV` value, then enable.
fn start(h: &mut Harness<'_>, entry: &Entry) {
    h.load(&entry.program);
    h.configure(0, &entry.program, SmSetup { clkdiv: 0, pins: entry.pins });
    // EXEC at full speed: with a slow divider an instruction waits for the
    // next step, and the next EXEC write would replace it.
    for &i in &entry.init {
        h.exec(0, i);
    }
    h.write(Reg::clkdiv(0), entry.clkdiv);
    h.enable(1);
}

type Verdict = Result<(), String>;

/// Fails the verdict with `what` unless `ok`.
fn check(ok: bool, what: impl FnOnce() -> String) -> Verdict {
    if ok { Ok(()) } else { Err(what()) }
}

/// System clocks per microsecond.
const US: usize = 60;

/// The level changes of channel `ch` in a capture: (sample, new level),
/// with the level at sample 0 first.
fn edges(samples: &[u16], ch: u8) -> Vec<(usize, bool)> {
    let mut out = Vec::new();
    let mut last = None;
    for (i, &s) in samples.iter().enumerate() {
        let v = s >> ch & 1 == 1;
        if last != Some(v) {
            out.push((i, v));
            last = Some(v);
        }
    }
    out
}

fn level(samples: &[u16], t: usize, ch: u8) -> bool {
    samples[t.min(samples.len() - 1)] >> ch & 1 == 1
}

/// `t` clocks as microseconds, for messages.
fn us(t: usize) -> String {
    format!("{:.2} us", t as f64 / US as f64)
}

/// Runs `words` through the chip: feeds them, drains RX into the result,
/// then runs `tail` more clocks. Stops early once `rx_count` words came back
/// and the FIFO is fed (if `rx_count` is given).
fn serve(h: &mut Harness<'_>, words: &[u32], tail: usize) -> Vec<u32> {
    let mut rx = Vec::new();
    feed(h, 0, words, |h| drain(h, 0, &mut rx));
    let mut left = tail;
    while left > 0 {
        let n = left.min(2000);
        h.ticks(n);
        left -= n;
        drain(h, 0, &mut rx);
    }
    rx
}

#[path = "heldout3/rgb_led_spi.rs"]
mod rgb_led_spi;

#[path = "heldout3/reference/rgb_led_spi.rs"]
mod ref_rgb_led_spi;

/// Broken copies of the references: the judge must refuse each.
mod broken {
    pub mod rgb_short_latch {
        pub use crate::ref_rgb_led_spi::{CLKDIV, init, pins};
        pub fn program() -> ferisc::Program {
            crate::ref_rgb_led_spi::ws2801(7)
        }
    }
    pub mod rgb_fast_clock {
        pub use crate::ref_rgb_led_spi::{init, pins, program};
        pub const CLKDIV: u32 = 6;
    }
}

#[test]
fn judge_rgb_led_spi() {
    assert_eq!(rgb_led_spi::judge(&entry!(ref_rgb_led_spi)), Ok(()));
    for (name, e) in [("short latch", entry!(broken::rgb_short_latch)), ("fast clock", entry!(broken::rgb_fast_clock))] {
        let v = rgb_led_spi::judge(&e);
        println!("{name}: {v:?}");
        assert!(v.is_err(), "{name} accepted");
    }
}

/// The judge test of one protocol: the reference passes, every broken copy
/// fails.
macro_rules! judged {
    ($test:ident, $judge:path, $reference:path, [$(($name:literal, $bad:path)),* $(,)?]) => {
        #[test]
        fn $test() {
            assert_eq!($judge(&entry!($reference)), Ok(()));
            $(
                let v = $judge(&entry!($bad));
                println!("{}: {v:?}", $name);
                assert!(v.is_err(), "{} accepted", $name);
            )*
        }
    };
}

/// Runs a judge body on a fresh chip and returns its verdict.
fn run(body: impl FnOnce(&mut Harness<'_>) -> Verdict) -> Verdict {
    let mut verdict = Err("the judge did not run".to_string());
    with_chip(|mut h| verdict = body(&mut h)).map_err(|e| e.to_string())?;
    verdict
}

#[path = "heldout3/seven_segment.rs"]
mod seven_segment;
#[path = "heldout3/reference/seven_segment.rs"]
mod ref_seven_segment;
mod broken_seven_segment {
    pub mod no_blank {
        pub use crate::ref_seven_segment::{CLKDIV, init, pins};
        pub fn program() -> ferisc::Program {
            crate::ref_seven_segment::mux(5, 99)
        }
    }
    pub mod slow {
        pub use crate::ref_seven_segment::{CLKDIV, init, pins};
        pub fn program() -> ferisc::Program {
            crate::ref_seven_segment::mux(1, 109)
        }
    }
}
judged!(judge_seven_segment, seven_segment::judge, ref_seven_segment, [("70 us blanking", broken_seven_segment::no_blank), ("1.1 ms digits", broken_seven_segment::slow)]);

#[path = "heldout3/kansas_city.rs"]
mod kansas_city;
#[path = "heldout3/reference/kansas_city.rs"]
mod ref_kansas_city;
mod broken_kansas_city {
    pub mod one_stop {
        pub use crate::ref_kansas_city::{CLKDIV, init, pins};
        pub fn program() -> ferisc::Program {
            crate::ref_kansas_city::kcs(1)
        }
    }
    pub mod off_frequency {
        pub use crate::ref_kansas_city::{init, pins, program};
        pub const CLKDIV: u32 = 395;
    }
}
judged!(judge_kansas_city, kansas_city::judge, ref_kansas_city, [("one stop bit", broken_kansas_city::one_stop), ("1.4 % slow", broken_kansas_city::off_frequency)]);

#[path = "heldout3/c64_tape.rs"]
mod c64_tape;
#[path = "heldout3/reference/c64_tape.rs"]
mod ref_c64_tape;
#[test]
fn judge_c64_tape() {
    assert_eq!(c64_tape::judge(&entry!(ref_c64_tape), ref_c64_tape::block), Ok(()));
    let v = c64_tape::judge(&entry!(ref_c64_tape), |d| ref_c64_tape::block_with(d, false));
    println!("even parity: {v:?}");
    assert!(v.is_err());
    mod slow {
        pub use crate::ref_c64_tape::{init, pins, program};
        pub const CLKDIV: u32 = 988;
    }
    let v = c64_tape::judge(&entry!(slow), ref_c64_tape::block);
    println!("3 % slow: {v:?}");
    assert!(v.is_err());
}

#[path = "heldout3/j1850_pwm.rs"]
mod j1850_pwm;
#[path = "heldout3/reference/j1850_pwm.rs"]
mod ref_j1850_pwm;
#[test]
fn judge_j1850_pwm() {
    assert_eq!(j1850_pwm::judge(&entry!(ref_j1850_pwm), ref_j1850_pwm::frame), Ok(()));
    let v = j1850_pwm::judge(&entry!(ref_j1850_pwm), |b| ref_j1850_pwm::frame_with(b, false));
    println!("bad CRC: {v:?}");
    assert!(v.is_err());
    mod slow {
        pub use crate::ref_j1850_pwm::{init, pins};
        pub const CLKDIV: u32 = 59;
        pub fn program() -> ferisc::Program {
            crate::ref_j1850_pwm::pwm(9)
        }
    }
    let v = j1850_pwm::judge(&entry!(slow), ref_j1850_pwm::frame);
    println!("9 us units: {v:?}");
    assert!(v.is_err());
}

#[path = "heldout3/mfm.rs"]
mod mfm;
#[path = "heldout3/reference/mfm.rs"]
mod ref_mfm;
mod broken_mfm {
    pub mod slow {
        pub use crate::ref_mfm::{init, pins, program};
        pub const CLKDIV: u32 = 2 | 4 << 16;
    }
    pub mod no_filler {
        pub use crate::ref_mfm::{CLKDIV, init, pins};
        pub fn program() -> ferisc::Program {
            crate::ref_mfm::mfm([22, 3, 7, 3, 20, 4, 5], false)
        }
    }
}
judged!(judge_mfm, mfm::judge, ref_mfm, [("0.5 % slow", broken_mfm::slow), ("no filler", broken_mfm::no_filler)]);

#[path = "heldout3/arm_tpiu.rs"]
mod arm_tpiu;
#[path = "heldout3/reference/arm_tpiu.rs"]
mod ref_arm_tpiu;
#[test]
fn judge_arm_tpiu() {
    assert_eq!(arm_tpiu::judge(&entry!(ref_arm_tpiu), ref_arm_tpiu::frames), Ok(()));
    // Frames without the low bits of the even slots.
    let v = arm_tpiu::judge(&entry!(ref_arm_tpiu), |d| {
        let mut w = ref_arm_tpiu::frames(d);
        for (i, x) in w.iter_mut().enumerate() {
            if i % 4 == 3 {
                *x &= 0x00FF_FFFF;
            }
        }
        w
    });
    println!("no auxiliary byte: {v:?}");
    assert!(v.is_err());
    mod no_sync {
        pub use crate::ref_arm_tpiu::{CLKDIV, init, pins};
        pub fn program() -> ferisc::Program {
            crate::ref_arm_tpiu::tpiu(false)
        }
    }
    let v = arm_tpiu::judge(&entry!(no_sync), ref_arm_tpiu::frames);
    println!("no sync packets: {v:?}");
    assert!(v.is_err());
}

#[path = "heldout3/centronics.rs"]
mod centronics;
#[path = "heldout3/reference/centronics.rs"]
mod ref_centronics;
mod broken_centronics {
    pub mod no_setup {
        pub use crate::ref_centronics::{init, pins};
        pub const CLKDIV: u32 = 29;
        pub fn program() -> ferisc::Program {
            crate::ref_centronics::host(0, 2, true)
        }
    }
    pub mod long_strobe {
        pub use crate::ref_centronics::{CLKDIV, init, pins};
        pub fn program() -> ferisc::Program {
            crate::ref_centronics::host(1, 6, true)
        }
    }
}
mod broken_centronics_ack {
    pub mod no_handshake {
        pub use crate::ref_centronics::{CLKDIV, init, pins};
        pub fn program() -> ferisc::Program {
            crate::ref_centronics::host(1, 2, false)
        }
    }
}
judged!(judge_centronics, centronics::judge, ref_centronics, [("500 ns setup", broken_centronics::no_setup), ("7 us strobe", broken_centronics::long_strobe), ("no handshake", broken_centronics_ack::no_handshake)]);

#[path = "heldout3/ieee488.rs"]
mod ieee488;
#[path = "heldout3/reference/ieee488.rs"]
mod ref_ieee488;
mod broken_ieee488 {
    pub mod no_settle {
        pub use crate::ref_ieee488::{init, pins};
        pub const CLKDIV: u32 = 29;
        pub fn program() -> ferisc::Program {
            crate::ref_ieee488::talker(0, true)
        }
    }
}
mod broken_ieee488_ndac {
    pub mod no_ndac {
        pub use crate::ref_ieee488::{CLKDIV, init, pins};
        pub fn program() -> ferisc::Program {
            crate::ref_ieee488::talker(1, false)
        }
    }
}
judged!(judge_ieee488, ieee488::judge, ref_ieee488, [("1 us settle", broken_ieee488::no_settle), ("ignores NDAC", broken_ieee488_ndac::no_ndac)]);

#[path = "heldout3/hdq.rs"]
mod hdq;
#[path = "heldout3/reference/hdq.rs"]
mod ref_hdq;
mod broken_hdq {
    pub mod late_sample {
        pub use crate::ref_hdq::{CLKDIV, init, pins};
        pub fn program() -> ferisc::Program {
            crate::ref_hdq::hdq(25)
        }
    }
    pub mod fast {
        pub use crate::ref_hdq::{init, pins, program};
        pub const CLKDIV: u32 = 239;
    }
}
judged!(judge_hdq, hdq::judge, ref_hdq, [("late sample", broken_hdq::late_sample), ("20 % fast", broken_hdq::fast)]);

#[path = "heldout3/sht1x.rs"]
mod sht1x;
#[path = "heldout3/reference/sht1x.rs"]
mod ref_sht1x;
mod broken_sht1x {
    pub mod no_ack {
        pub use crate::ref_sht1x::{CLKDIV, init, pins};
        pub fn program() -> ferisc::Program {
            crate::ref_sht1x::sht(false)
        }
    }
    pub mod fast {
        pub use crate::ref_sht1x::{init, pins, program};
        pub const CLKDIV: u32 = 29;
    }
}
judged!(judge_sht1x, sht1x::judge, ref_sht1x, [("no ACK", broken_sht1x::no_ack), ("500 ns SCK halves", broken_sht1x::fast)]);

#[path = "heldout3/adns5020.rs"]
mod adns5020;
#[path = "heldout3/reference/adns5020.rs"]
mod ref_adns5020;
mod broken_adns5020 {
    pub mod short_turnaround {
        pub use crate::ref_adns5020::{init, pins};
        pub const CLKDIV: u32 = 29;
        pub fn program() -> ferisc::Program {
            crate::ref_adns5020::adns(0)
        }
    }
    pub mod fast {
        pub use crate::ref_adns5020::{init, pins, program};
        pub const CLKDIV: u32 = 19;
    }
}
judged!(judge_adns5020, adns5020::judge, ref_adns5020, [("2.5 us turnaround", broken_adns5020::short_turnaround), ("3 MHz SCLK", broken_adns5020::fast)]);

#[path = "heldout3/sle44xx.rs"]
mod sle44xx;
#[path = "heldout3/reference/sle44xx.rs"]
mod ref_sle44xx;
#[test]
fn judge_sle44xx() {
    use ref_sle44xx as r;
    let host = || sle44xx::Host { atr: r::atr, read_main: r::read_main, read_protection: r::read_protection, bytes: r::bytes };
    assert_eq!(sle44xx::judge(&entry!(ref_sle44xx), host()), Ok(()));
    mod fast {
        pub use crate::ref_sle44xx::{init, pins, program};
        pub const CLKDIV: u32 = 299;
    }
    let v = sle44xx::judge(&entry!(fast), host());
    println!("5 us CLK halves: {v:?}");
    assert!(v.is_err());
    let v = sle44xx::judge(&entry!(ref_sle44xx), sle44xx::Host { read_main: |a| {
        let mut w = r::read_main(a);
        w[1] -= 1;
        w
    }, ..host() });
    println!("no final pulse: {v:?}");
    assert!(v.is_err());
}

#[path = "heldout3/unio.rs"]
mod unio;
#[path = "heldout3/reference/unio.rs"]
mod ref_unio;
#[test]
fn judge_unio() {
    use ref_unio as r;
    let host = || unio::Host { read: r::read, bytes: r::bytes };
    assert_eq!(unio::judge(&entry!(ref_unio), host()), Ok(()));
    mod slow {
        pub use crate::ref_unio::{init, pins, program};
        pub const CLKDIV: u32 = 159;
    }
    let v = unio::judge(&entry!(slow), host());
    println!("6.7 % slow: {v:?}");
    assert!(v.is_err());
    let v = unio::judge(&entry!(ref_unio), unio::Host { bytes: |rx| Some(r::bytes(rx).unwrap_or_default()), ..host() });
    println!("ignores SAK: {v:?}");
    assert!(v.is_err());
}

#[path = "heldout3/cjtag.rs"]
mod cjtag;
#[path = "heldout3/reference/cjtag.rs"]
mod ref_cjtag;
#[test]
fn judge_cjtag() {
    use ref_cjtag as r;
    let host = || cjtag::Host { activate: r::activate, scan: r::scan, tdo: r::tdo };
    assert_eq!(cjtag::judge(&entry!(ref_cjtag), host()), Ok(()));
    mod four_toggles {
        pub use crate::ref_cjtag::{CLKDIV, init, pins};
        pub fn program() -> ferisc::Program {
            crate::ref_cjtag::probe(8)
        }
    }
    let v = cjtag::judge(&entry!(four_toggles), host());
    println!("8 escape edges: {v:?}");
    assert!(v.is_err());
    let v = cjtag::judge(&entry!(ref_cjtag), cjtag::Host {
        scan: |p| {
            let mut w = r::scan(p);
            for x in &mut w[1..] {
                *x |= 0x2492_4924; // drive TMSC low in TDO slots too
            }
            w
        },
        ..host()
    });
    println!("drives TDO: {v:?}");
    assert!(v.is_err());
}

#[path = "heldout3/updi.rs"]
mod updi;
#[path = "heldout3/reference/updi.rs"]
mod ref_updi;
#[test]
fn judge_updi() {
    use ref_updi as r;
    let host = || updi::Host { command: r::command, received: r::received };
    assert_eq!(updi::judge(&entry!(ref_updi), host()), Ok(()));
    mod fast {
        pub use crate::ref_updi::{CLKDIV, init, pins};
        pub fn program() -> ferisc::Program {
            crate::ref_updi::programmer(7)
        }
    }
    let v = updi::judge(&entry!(fast), host());
    println!("12.5 % fast: {v:?}");
    assert!(v.is_err());
    let v = updi::judge(&entry!(ref_updi), updi::Host { received: |rx| rx.iter().map(|&w| Some(w as u8)).collect(), ..host() });
    println!("no parity check: {v:?}");
    assert!(v.is_err());
}

#[path = "heldout3/adb.rs"]
mod adb;
#[path = "heldout3/reference/adb.rs"]
mod ref_adb;
#[test]
fn judge_adb() {
    use ref_adb as r;
    let host = || adb::Host { talk: r::talk, listen: r::listen, answer: r::answer };
    assert_eq!(adb::judge(&entry!(ref_adb), host()), Ok(()));
    mod slow {
        pub use crate::ref_adb::{init, pins, program};
        pub const CLKDIV: u32 = 155;
    }
    let v = adb::judge(&entry!(slow), host());
    println!("4 % slow: {v:?}");
    assert!(v.is_err());
    let v = adb::judge(&entry!(ref_adb), adb::Host { listen: |c, d| r::listen(c, d.rotate_left(1)), ..host() });
    println!("Listen data rotated: {v:?}");
    assert!(v.is_err());
}

#[path = "heldout3/lanc.rs"]
mod lanc;
#[path = "heldout3/reference/lanc.rs"]
mod ref_lanc;
mod broken_lanc {
    // Corrected after the first run: with the sheet's rule, release 24 (3.5 us
    // before the bit ends) is right and release 21 (13 us before) is wrong.
    pub mod reference {
        pub use crate::ref_lanc::{CLKDIV, init, pins};
        pub fn program() -> ferisc::Program {
            crate::ref_lanc::controller(24)
        }
    }
    pub mod early_release {
        pub use crate::ref_lanc::{CLKDIV, init, pins, program};
    }
    pub mod slow {
        pub use super::reference::{init, pins, program};
        pub const CLKDIV: u32 = 251;
    }
}
judged!(judge_lanc, lanc::judge, broken_lanc::reference, [("13 us before the bit end", broken_lanc::early_release), ("5 % slow", broken_lanc::slow)]);

// The authors' hand-ins, as handed in (heldout/round3/handin/). Each test
// prints the judge's verdict; the first run of each is the score (RESULTS.md).
#[path = "../../../heldout/round3/handin/rgb_led_spi.rs"]
#[allow(dead_code)]
mod h_rgb_led_spi;
#[test]
fn handin_rgb_led_spi() {
    let v = rgb_led_spi::judge(&entry!(h_rgb_led_spi));
    println!("verdict rgb_led_spi: {v:?}");
    assert_eq!(v, Ok(()));
}
#[path = "../../../heldout/round3/handin/seven_segment.rs"]
#[allow(dead_code)]
mod h_seven_segment;
#[test]
fn handin_seven_segment() {
    let v = seven_segment::judge(&entry!(h_seven_segment));
    println!("verdict seven_segment: {v:?}");
    assert_eq!(v, Ok(()));
}
#[path = "../../../heldout/round3/handin/kansas_city.rs"]
#[allow(dead_code)]
mod h_kansas_city;
#[test]
fn handin_kansas_city() {
    let v = kansas_city::judge(&entry!(h_kansas_city));
    println!("verdict kansas_city: {v:?}");
    // Failed as handed in (RESULTS.md); see corrected_kansas_city.
    assert!(v.is_err());
}
#[path = "../../../heldout/round3/handin/mfm.rs"]
#[allow(dead_code)]
mod h_mfm;
#[test]
fn handin_mfm() {
    let v = mfm::judge(&entry!(h_mfm));
    println!("verdict mfm: {v:?}");
    assert_eq!(v, Ok(()));
}
#[path = "../../../heldout/round3/handin/centronics.rs"]
#[allow(dead_code)]
mod h_centronics;
#[test]
fn handin_centronics() {
    let v = centronics::judge(&entry!(h_centronics));
    println!("verdict centronics: {v:?}");
    assert_eq!(v, Ok(()));
}
#[path = "../../../heldout/round3/handin/ieee488.rs"]
#[allow(dead_code)]
mod h_ieee488;
#[test]
fn handin_ieee488() {
    let v = ieee488::judge(&entry!(h_ieee488));
    println!("verdict ieee488: {v:?}");
    assert_eq!(v, Ok(()));
}
#[path = "../../../heldout/round3/handin/hdq.rs"]
#[allow(dead_code)]
mod h_hdq;
#[test]
fn handin_hdq() {
    let v = hdq::judge(&entry!(h_hdq));
    println!("verdict hdq: {v:?}");
    assert_eq!(v, Ok(()));
}
#[path = "../../../heldout/round3/handin/sht1x.rs"]
#[allow(dead_code)]
mod h_sht1x;
#[test]
fn handin_sht1x() {
    let v = sht1x::judge(&entry!(h_sht1x));
    println!("verdict sht1x: {v:?}");
    assert_eq!(v, Ok(()));
}
#[path = "../../../heldout/round3/handin/adns5020.rs"]
#[allow(dead_code)]
mod h_adns5020;
#[test]
fn handin_adns5020() {
    let v = adns5020::judge(&entry!(h_adns5020));
    println!("verdict adns5020: {v:?}");
    assert_eq!(v, Ok(()));
}
#[path = "../../../heldout/round3/handin/lanc.rs"]
#[allow(dead_code)]
mod h_lanc;
#[test]
fn handin_lanc() {
    let v = lanc::judge(&entry!(h_lanc));
    println!("verdict lanc: {v:?}");
    // Failed as handed in (RESULTS.md); see corrected_lanc.
    assert!(v.is_err());
}
#[path = "../../../heldout/round3/handin/c64_tape.rs"]
#[allow(dead_code)]
mod h_c64_tape;
#[test]
fn handin_c64_tape() {
    let v = c64_tape::judge(&entry!(h_c64_tape), h_c64_tape::block);
    println!("verdict c64_tape: {v:?}");
    assert_eq!(v, Ok(()));
}
#[path = "../../../heldout/round3/handin/j1850_pwm.rs"]
#[allow(dead_code)]
mod h_j1850_pwm;
#[test]
fn handin_j1850_pwm() {
    let v = j1850_pwm::judge(&entry!(h_j1850_pwm), h_j1850_pwm::frame);
    println!("verdict j1850_pwm: {v:?}");
    assert_eq!(v, Ok(()));
}
#[path = "../../../heldout/round3/handin/arm_tpiu.rs"]
#[allow(dead_code)]
mod h_arm_tpiu;
#[test]
fn handin_arm_tpiu() {
    let v = arm_tpiu::judge(&entry!(h_arm_tpiu), h_arm_tpiu::frames);
    println!("verdict arm_tpiu: {v:?}");
    assert_eq!(v, Ok(()));
}
#[path = "../../../heldout/round3/handin/sle44xx.rs"]
#[allow(dead_code)]
mod h_sle44xx;
#[test]
fn handin_sle44xx() {
    let v = sle44xx::judge(&entry!(h_sle44xx), sle44xx::Host { atr: h_sle44xx::atr, read_main: h_sle44xx::read_main, read_protection: h_sle44xx::read_protection, bytes: h_sle44xx::bytes });
    println!("verdict sle44xx: {v:?}");
    // Failed as handed in (RESULTS.md); see corrected_sle44xx.
    assert!(v.is_err());
}
#[path = "../../../heldout/round3/handin/unio.rs"]
#[allow(dead_code)]
mod h_unio;
#[test]
fn handin_unio() {
    let v = unio::judge(&entry!(h_unio), unio::Host { read: h_unio::read, bytes: h_unio::bytes });
    println!("verdict unio: {v:?}");
    assert_eq!(v, Ok(()));
}
#[path = "../../../heldout/round3/handin/cjtag.rs"]
#[allow(dead_code)]
mod h_cjtag;
#[test]
fn handin_cjtag() {
    let v = cjtag::judge(&entry!(h_cjtag), cjtag::Host { activate: h_cjtag::activate, scan: h_cjtag::scan, tdo: h_cjtag::tdo });
    println!("verdict cjtag: {v:?}");
    // Failed as handed in (RESULTS.md); see corrected_cjtag.
    assert!(v.is_err());
}
#[path = "../../../heldout/round3/handin/updi.rs"]
#[allow(dead_code)]
mod h_updi;
#[test]
fn handin_updi() {
    let v = updi::judge(&entry!(h_updi), updi::Host { command: h_updi::command, received: h_updi::received });
    println!("verdict updi: {v:?}");
    assert_eq!(v, Ok(()));
}
#[path = "../../../heldout/round3/handin/adb.rs"]
#[allow(dead_code)]
mod h_adb;
#[test]
fn handin_adb() {
    let v = adb::judge(&entry!(h_adb), adb::Host { talk: h_adb::talk, listen: h_adb::listen, answer: h_adb::answer });
    println!("verdict adb: {v:?}");
    assert_eq!(v, Ok(()));
}

// Hand-ins corrected by their authors with the judge's message in hand
// (heldout/round3/handin/corrected/), listed as corrected in RESULTS.md.
#[path = "../../../heldout/round3/handin/corrected/kansas_city.rs"]
#[allow(dead_code)]
mod c_kansas_city;
#[test]
fn corrected_kansas_city() {
    let v = kansas_city::judge(&entry!(c_kansas_city));
    println!("verdict kansas_city (corrected): {v:?}");
    assert_eq!(v, Ok(()));
}
#[path = "../../../heldout/round3/handin/corrected/lanc.rs"]
#[allow(dead_code)]
mod c_lanc;
#[test]
fn corrected_lanc() {
    let v = lanc::judge(&entry!(c_lanc));
    println!("verdict lanc (corrected): {v:?}");
    assert_eq!(v, Ok(()));
}
#[path = "../../../heldout/round3/handin/corrected/cjtag.rs"]
#[allow(dead_code)]
mod c_cjtag;
#[test]
fn corrected_cjtag() {
    let v = cjtag::judge(&entry!(c_cjtag), cjtag::Host { activate: c_cjtag::activate, scan: c_cjtag::scan, tdo: c_cjtag::tdo });
    println!("verdict cjtag (corrected): {v:?}");
    assert_eq!(v, Ok(()));
}
#[path = "../../../heldout/round3/handin/corrected/sle44xx.rs"]
#[allow(dead_code)]
mod c_sle44xx;
#[test]
fn corrected_sle44xx() {
    let v = sle44xx::judge(&entry!(c_sle44xx), sle44xx::Host { atr: c_sle44xx::atr, read_main: c_sle44xx::read_main, read_protection: c_sle44xx::read_protection, bytes: c_sle44xx::bytes });
    println!("verdict sle44xx (corrected): {v:?}");
    assert_eq!(v, Ok(()));
}
