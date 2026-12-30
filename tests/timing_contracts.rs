//! Timing contracts: for every protocol program, the step counts between
//! the events of its timing (output and side-set edges, input samples), on
//! every path through the code, as `ferisc::timing::Timing` finds them
//! without running it. A program whose edges could come early or late on
//! some path (a branch one step longer than the other, a forgotten delay)
//! gets an interval its contract does not allow, so this test fails.
//!
//! Where the timing is a function of the program's parameters, the
//! contract is that function, checked at two parameter sets; the others are
//! the exact sets of the programs as they are, so any change to their
//! timing must be looked at and the contract updated.
//!
//! The same contracts are written in each program's `#[program(timing(..))]`,
//! where the macro checks them while compiling, and every build checks them
//! again (`contracts_are_checked_at_compile_time`); the lists here are the
//! independent check of those formulas.

use ferisc::programs::*;
use ferisc::timing::{Contract, Timing, Violation};
use std::collections::BTreeSet;

#[track_caller]
fn check(name: &str, program: &ferisc::Program, expected: &[u32], after_wait: &[u32], data_dependent: bool) {
    CHECKING.with(|c| c.set(true));
    let t = Timing::from_program(program);
    let want = Timing {
        intervals: expected.iter().copied().collect::<BTreeSet<_>>(),
        after_wait: after_wait.iter().copied().collect(),
        data_dependent,
        computed_jump: t.computed_jump,
    };
    assert_eq!(t, want, "{name}");
    // The loader's check accepts it with the same contract.
    let mut contract = Contract::new(expected).after_wait(after_wait);
    if data_dependent {
        contract = contract.data_dependent();
    }
    if t.computed_jump {
        contract = contract.computed_jump();
    }
    if let Err(refusal) = contract.certify(program) {
        panic!("{name}: {refusal}");
    }
    CHECKING.with(|c| c.set(false));
}

/// Every parameter value up to 255 (single parameter), every pair up to 63
/// and every triple up to 31: the delay field of an instruction holds at
/// most 31, so a larger value only goes into a counted loop the walk
/// treats the same way.
fn all1() -> Vec<u8> {
    (0..=255).collect()
}
fn all2() -> Vec<(u8, u8)> {
    (0..=63).flat_map(|a| (0..=63).map(move |b| (a, b))).collect()
}
fn all3() -> Vec<(u8, u8, u8)> {
    (0..=31).flat_map(|a| (0..=31).flat_map(move |b| (0..=31).map(move |c| (a, b, c)))).collect()
}

thread_local!(static CHECKING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

/// Runs `body` for every parameter set that the programs accept: a set
/// whose program cannot be built (the constructor rejects it) is skipped,
/// a contract that does not hold fails the test.
#[track_caller]
fn every<P: Copy + std::fmt::Debug + std::panic::RefUnwindSafe>(name: &str, sets: Vec<P>, body: impl Fn(P) + std::panic::RefUnwindSafe) {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut accepted = 0usize;
    for p in sets {
        CHECKING.with(|c| c.set(false));
        match std::panic::catch_unwind(|| body(p)) {
            Ok(()) => accepted += 1,
            Err(e) if CHECKING.with(|c| c.get()) => {
                std::panic::set_hook(hook);
                let msg = e.downcast_ref::<String>().cloned().unwrap_or_default();
                eprintln!("contract fails for {name} = {p:?}: {msg}");
                std::panic::resume_unwind(e);
            }
            Err(_) => {}
        }
    }
    std::panic::set_hook(hook);
    eprintln!("{name}: {accepted} parameter sets");
    assert!(accepted >= 2, "{name}: only {accepted} parameter sets accepted");
}

/// Contracts that follow from the parameters (`n` steps a bit, `h` a half
/// bit, phases of a clock...), for every parameter value the programs
/// accept.
#[test]
fn parametric_contracts() {
    // UART: every edge one bit after the last; the receiver samples the
    // first data bit 1.5 bits after the start bit's edge, then every bit.
    every("uart::tx", all1(), |n| {
        #[allow(unused_variables)]
        let (b, h) = (u32::from(n), 3 * u32::from(n) / 2);
        check("uart::tx", &uart::tx(n), &[b], &[], false);
    });
    every("uart::rx", all1(), |n| {
        #[allow(unused_variables)]
        let (b, h) = (u32::from(n), 3 * u32::from(n) / 2);
        check("uart::rx", &uart::rx(n, 4), &[b, h], &[h], false);
    });
    every("uart::tx_frame 1 stop", all1(), |n| {
        #[allow(unused_variables)]
        let (b, h) = (u32::from(n), 3 * u32::from(n) / 2);
        check("uart::tx_frame 1 stop", &uart::tx_frame(n, 7, 1), &[b], &[], false);
    });
    every("uart::tx_frame 2 stops", all1(), |n| {
        #[allow(unused_variables)]
        let (b, h) = (u32::from(n), 3 * u32::from(n) / 2);
        check("uart::tx_frame 2 stops", &uart::tx_frame(n, 8, 2), &[b, 2 * b], &[], false);
    });
    every("uart::rx_frame", all1(), |n| {
        #[allow(unused_variables)]
        let (b, h) = (u32::from(n), 3 * u32::from(n) / 2);
        check("uart::rx_frame", &uart::rx_frame(n, 9, 4), &[b, h], &[h], false);
    });
    every("lin::tx", all1(), |n| {
        #[allow(unused_variables)]
        let (b, h) = (u32::from(n), 3 * u32::from(n) / 2);
        check("lin::tx", &lin::tx(n), &[b], &[], false);
    });
    every("sdi12::rx", all1(), |n| {
        #[allow(unused_variables)]
        let (b, h) = (u32::from(n), 3 * u32::from(n) / 2);
        check("sdi12::rx", &sdi12::rx(n, 4), &[b, h], &[h], false);
    });
    // SDI-12 and RS-485: the driver enable 1 step before the start bit.
    every("sdi12::tx", all1(), |n| {
        #[allow(unused_variables)]
        let (b, h) = (u32::from(n), 3 * u32::from(n) / 2);
        check("sdi12::tx", &sdi12::tx(n), &[1, 2, b, b + 1], &[], false);
    });
    every("rs485::tx", all1(), |n| {
        #[allow(unused_variables)]
        let (b, h) = (u32::from(n), 3 * u32::from(n) / 2);
        check("rs485::tx", &rs485::tx(n, 8), &[1, b], &[], false);
    });
    every("manchester::tx", all1(), |half| {
        check("manchester::tx", &manchester::tx(half), &[u32::from(half)], &[], false);
    });
    every("manchester::rx", all1(), |half| {
        // Read 3/4 of a bit after the edge in the middle of each bit.
        let h = u32::from(half);
        check("manchester::rx", &manchester::rx(half), &[1, 2, 3 * h / 2 - 1], &[1, 2], false);
    });
    every("bmc::rx", all1(), |half| {
        let h = u32::from(half);
        check("bmc::rx", &bmc::rx(half), &[1, 2, 3 * h / 2 - 2], &[1, 2], false);
    });
    every("dali::tx", all1(), |half| {
        let h = u32::from(half);
        // Half bits, and the 4 half bits of the stop condition; the
        // receiver samples at 3/4 of each bit.
        check("dali::tx", &dali::tx(half, 16), &[h, 4 * h], &[], false);
        check("dali::rx", &dali::rx(half, 16), &[2 * h, 7 * h / 2], &[7 * h / 2], false);
    });
    every("parallel::out", all2(), |(width, steps)| {
        check("parallel::out", &parallel::out(width, steps), &[u32::from(steps)], &[], false);
        check("parallel::capture", &parallel::capture(width, steps, None), &[u32::from(steps)], &[], false);
    });
    every("spi::master", all2(), |(low, high)| {
        let (l, hi) = (u32::from(low), u32::from(high));
        check("spi::master", &spi::master(low, high, 8), &[l, hi], &[], false);
        check("clock::square", &clock::square(high, low), &[l, hi], &[], false);
    });
    every("clock::burst", all2(), |(high, low)| {
        let (hi, l) = (u32::from(high), u32::from(low));
        check("clock::burst", &clock::burst(high, low), &[2, hi, l, l + 3], &[], false);
    });
    every("ws2812::tx", all3(), |(t1, t2, t3)| {
        // High for t1 (0) or t1 + t2 (1), low for the rest of the bit.
        let [a, b, c] = [t1, t2, t3].map(u32::from);
        let w = [a, c, a + b, b + c];
        check("ws2812::tx", &ws2812::tx(t1, t2, t3), &w, &[], false);
        check("ws2812::tx_rgbw", &ws2812::tx_rgbw(t1, t2, t3), &w, &[], false);
    });
    every("hx711::read", all3(), |(pulses, high, low)| {
        // High phases, low phases (one more step in the 24 data bits).
        let (hi, l) = (u32::from(high), u32::from(low));
        let mut w = vec![2, hi, l + 1];
        if pulses > 25 {
            w.push(l);
        }
        check("hx711::read", &hx711::read(pulses, high, low), &w, &[2], false);
    });
    every("sensing::keypad", all1(), |settle| {
        check("sensing::keypad", &sensing::keypad(4, 4, settle), &[1, 3, u32::from(settle)], &[], false);
    });
    every("pulse::ranger", all1(), |trigger| {
        check("pulse::ranger", &pulse::ranger(trigger), &[2, 5, u32::from(trigger)], &[2], false);
    });
    every("mdio::controller", all1(), |half| {
        let h = u32::from(half);
        check("mdio::controller", &mdio::controller(half), &[h, h + 1, h + 3], &[], false);
    });
    every("i2c::controller", all1(), |quarter| {
        let q = u32::from(quarter);
        let w: Vec<u32> = [0, 3, 4, 6, 7, 9, 10].iter().map(|d| q + d).collect();
        check("i2c::controller", &i2c::controller(quarter), &w, &[q], false);
    });
    every("ir::tx", all2(), |(high, low)| {
        let (hi, l) = (u32::from(high), u32::from(low));
        check("ir::tx", &ir::tx(high, low), &[hi, l, l + 2], &[], false);
    });
    every("ssi::read", all1(), |half| {
        check("ssi::read", &ssi::read(13, half), &[2, 3, u32::from(half)], &[], false);
    });
    every("wiegand::tx", all1(), |pulse| {
        // The gap between pulses is a loop of 32-step turns.
        let p = u32::from(pulse);
        check("wiegand::tx", &wiegand::tx(26, pulse, 0), &[p, p + 1, 37], &[], true);
    });
    // Held-out round (heldout/RESULTS.md).
    every("sdq::tx", all1(), |n| {
        // Quarter-bit steps: low for 1 or 3 quarters, high for the rest.
        let q = u32::from(n) / 4;
        check("sdq::tx", &sdq::tx(n), &[q, 2 * q], &[], false);
    });
    every("caliper::tx", all2(), |(low, high)| {
        let (l, hi) = (u32::from(low), u32::from(high));
        check("caliper::tx", &caliper::tx(low, high), &[2, l, hi, hi + 2], &[], false);
    });
    every("pdi::programmer", all1(), |half| {
        // PDI_CLK keeps one period, across frames too.
        check("pdi::programmer", &pdi::programmer(half), &[u32::from(half)], &[], false);
    });
    every("sda2506::writer", all2(), |(half, busy)| {
        let h = u32::from(half);
        check("sda2506::writer", &sda2506::writer(half, busy), &[1, 2, h, h + 18], &[], true);
    });
    every("rfid::field", all1(), |half| {
        // Carrier half periods; a gap is a loop of 2 half periods a turn.
        let h = u32::from(half);
        check("rfid::field", &rfid::field(half), &[h, 3 * h + 2], &[], true);
    });
    // Programs written for sigrok's decoders (tests/sigrok.rs).
    // Maple Bus: a level every phase; the start pattern's last pulse and
    // the idle-to-start gap 4 steps longer.
    every("maple::host_tx", all1(), |p| {
        let p = u32::from(p);
        check("maple::host_tx", &maple::host_tx(p as u8), &[p, p + 4], &[], false);
    });
    check("ac97::link", &ac97::link(), &[1], &[], false);
    // AUD: AUDCK half periods of h; AUDSYNC and the nibble change 1 to 3
    // steps apart within the low half.
    every("aud::trace", all2(), |(n, h)| {
        let h = u32::from(h);
        check("aud::trace", &aud::trace(n, h as u8), &[1, 2, h - 3, h - 2, h - 1, h], &[], false);
    });
    // PT2262 / EV1527: pulses of T and 3T; the sync's 31 T low is a loop of
    // T rounds (the walk counts one).
    every("ook::encoder", all1(), |t| {
        let t = u32::from(t);
        check("ook::encoder", &ook::encoder(t as u8), &[t, 3 * t, t + 31], &[], true);
    });
    // STEP high h steps, low set by the data.
    every("stepper::steps", all1(), |h| {
        check("stepper::steps", &stepper::steps(h), &[1, 2, 3, 4, u32::from(h)], &[], true);
    });
    // ST7735: SCK half periods of h, D/C and CS a step or two apart.
    every("st7735::write", all1(), |h| {
        let h = u32::from(h);
        check("st7735::write", &st7735::write(h as u8), &[1, 2, 4, h - 1, h], &[], false);
    });
    // ISO 14443-A: pauses of a quarter bit, 1, 3, 5 or 7 quarters apart;
    // the 2-bit idle after a frame.
    every("iso14443a::reader_tx", all1(), |q| {
        let q = u32::from(q);
        check("iso14443a::reader_tx", &iso14443a::reader_tx(q as u8), &[q, 3 * q, 5 * q, 7 * q, 66 + q, 66 + 3 * q, 66 + 5 * q], &[], false);
    });
    // DSI: half bits, and the 2-bit idle bus.
    every("dsi::tx", all1(), |h| {
        let h = u32::from(h);
        check("dsi::tx idle high", &dsi::tx(h as u8, true), &[h, 4 * h], &[], false);
        check("dsi::tx idle low", &dsi::tx(h as u8, false), &[h, 4 * h], &[], false);
    });
    // Commodore IEC: bit phases of t; the handshakes wait on DATA.
    every("iec::controller", all1(), |t| {
        let t = u32::from(t);
        check("iec::controller", &iec::controller(t as u8), &[1, 2, t, t + 1, t + 3], &[1, 2], false);
    });
}

/// The exact timing of the other programs (parameters as in their tests).
#[test]
fn fixed_contracts() {
    let list: Vec<(&str, ferisc::Program, &[u32], &[u32], bool, bool)> = vec![
        ("arinc429::tx(30)", arinc429::tx(30), &[30, 90], &[], true, false),
        ("biss::read(18,4)", biss::read(18, 4), &[1, 2, 3, 4, 5], &[], false, false),
        ("can::tx", can::tx(), &[1, 2, 4, 6, 64, 65], &[], false, false),
        ("can::rx", can::rx(1), &[2, 4, 5, 6, 9, 37], &[6], false, false),
        ("can_fd::tx(20)", can_fd::tx(20), &[1, 2, 3, 4, 10], &[], false, false),
        ("can_fd::rx(20)", can_fd::rx(20, 0), &[1, 2, 3, 4, 6, 9, 14, 15, 16, 17, 19], &[4], false, false),
        ("can_fd::checker(20,17)", can_fd::checker(20, false, 0), &[1, 2, 3, 10, 11, 12, 20], &[1], false, false),
        ("can_fd::checker(20,21)", can_fd::checker(20, true, 0), &[1, 2, 3, 10, 11, 12, 20], &[1], false, false),
        ("cec::initiator", cec::initiator(), &[9, 12, 16, 18, 21, 22, 74], &[], false, false),
        ("dcc::tx", dcc::tx(), &[29, 50], &[], false, false),
        ("dht::read(18)", dht::read(18), &[3, 36, 41], &[3, 41], true, false),
        ("dmx512::tx", dmx512::tx(), &[4, 8, 9, 13, 35], &[], true, false),
        ("dmx512::rx", dmx512::rx(), &[4, 6], &[6], false, false),
        ("dshot::tx", dshot::tx(), &[2, 3, 5, 6], &[], false, false),
        ("ethernet::tx", ethernet::tx(), &[1, 2, 3, 6, 16, 37, 70], &[], true, false),
        ("ethernet::rx", ethernet::rx(1, 2), &[1, 2, 3], &[1], false, false),
        ("flexray::tx(6,8)", flexray::tx(6, 8), &[1, 2, 3, 5, 6], &[], false, false),
        ("flexray::rx(6)", flexray::rx(6), &[1, 2], &[1, 2], false, false),
        ("hd44780::write", hd44780::write(), &[2, 19], &[], true, false),
        ("hdlc::tx", hdlc::tx(), &[1, 2, 3, 4, 24], &[], false, false),
        ("i2c::monitor", i2c::monitor(0, 2), &[1], &[1], false, false),
        ("i2c::target", i2c::target(0x42, 0), &[1, 2, 6], &[1, 2, 6], false, true),
        ("i2s::tx(16)", i2s::tx(16), &[1], &[], false, false),
        ("i2s::rx(16)", i2s::rx(16), &[2], &[], false, false),
        ("iso7816::reader(24)", iso7816::reader(24), &[1, 2, 3, 4, 6, 8, 11, 13, 24, 50], &[13, 50], false, false),
        ("j1850::tx", j1850::tx(), &[16, 32, 50, 78], &[], false, false),
        ("j1850::rx", j1850::rx(), &[], &[], false, false),
        ("joybus::host", joybus::host(), &[2, 4, 6], &[4, 6], false, false),
        ("jtag::probe(2,2)", jtag::probe(2, 2), &[2, 3], &[], false, false),
        ("mil1553::tx(3)", mil1553::tx(3), &[1, 2, 3, 4, 5, 7], &[], false, false),
        ("mil1553::rx(3)", mil1553::rx(3), &[2, 3, 5, 8], &[2, 3, 8], false, false),
        ("nes::read(8,6)", nes::read(8, 6), &[1, 6, 8, 12], &[], false, false),
        ("nec::rx", nec::rx(), &[1, 12, 36, 67], &[12, 36, 67], false, false),
        ("onewire::controller", onewire::controller(), &[6, 9, 13, 14, 33, 40, 41, 45, 69], &[], true, false),
        ("parallel::i8080", parallel::i8080(), &[1], &[], false, false),
        ("pjdl::tx", pjdl::tx(), &[2, 11, 29], &[], false, false),
        ("pdm::mic", pdm::mic(), &[1], &[], false, false),
        ("pdm::out", pdm::out(), &[1], &[], false, false),
        ("ppm::tx", ppm::tx(false), &[3], &[], true, false),
        ("ps2::rx", ps2::rx(), &[3], &[3], false, false),
        ("ps2::host_tx", ps2::host_tx(), &[1, 3, 5, 32], &[1, 3], false, false),
        ("pulse::high_width", pulse::high_width(), &[2], &[2], false, false),
        ("pulse::levels", pulse::levels(), &[2, 4, 5], &[], false, false),
        ("pulse::period", pulse::period(), &[2, 4, 5], &[], false, false),
        ("pwm::out", pwm::out(), &[2, 4, 6, 8], &[], true, false),
        ("qspi::read", qspi::read(), &[1, 2, 3], &[], false, false),
        ("quadrature::counter", quadrature::counter(), &[], &[], false, true),
        ("sbus::rx", sbus::rx(4), &[10, 15], &[15], false, false),
        ("sbus::tx", sbus::tx(), &[10, 21], &[], false, false),
        ("sd::bus", sd::bus(), &[1, 2, 3, 4, 5, 6, 7, 8], &[], false, false),
        ("sensing::sigma_delta", sensing::sigma_delta(), &[1, 2], &[], false, false),
        ("sensing::touch", sensing::touch(), &[2, 5, 32], &[], false, false),
        ("sent::tx", sent::tx(), &[5, 7, 51], &[], true, false),
        ("shift_register::out(8)", shift_register::out(8), &[1, 2], &[], false, false),
        ("shift_register::input(8)", shift_register::input(8), &[1, 2], &[], false, false),
        ("spdif::tx", spdif::tx(), &[1], &[], false, false),
        ("spi::target(8)", spi::target(8), &[1, 2, 3], &[1, 2, 3], false, false),
        ("spi::select", spi::select(), &[1], &[1], false, false),
        ("spi::master_mode(0,3,2,16)", spi::master_mode(0, 3, 2, 16), &[2, 3], &[], false, false),
        ("spi::master_mode(3,3,2,16)", spi::master_mode(3, 3, 2, 16), &[2, 3, 6], &[], false, false),
        ("swd::probe(2,2)", swd::probe(2, 2), &[2, 3, 4, 6], &[], false, false),
        ("tdm::tx(4,16)", tdm::tx(4, 16), &[1], &[], false, false),
        ("timed::stamp_edges", timed::stamp_edges(), &[], &[], false, false),
        ("timed::pulse_at(3)", timed::pulse_at(3), &[1, 3], &[1], false, false),
        ("timed::pins_at(4)", timed::pins_at(4), &[1], &[1], false, false),
        ("timed::uart_tx_at(8)", timed::uart_tx_at(8), &[1, 8], &[1], false, false),
        ("usb::rx(11)", usb::rx(11, 5), &[1, 2, 4, 5], &[1], false, false),
        ("usb::half_duplex(11,3)", usb::half_duplex(11, 3, 5), &[1, 2, 3, 4, 5, 6, 11], &[3, 4], false, false),
        ("usb::rx(5) full speed", usb::rx(5, 5), &[1, 2, 4, 5], &[1], false, false),
        ("usb::half_duplex(5,1) full speed", usb::half_duplex(5, 1, 5), &[1, 2, 3, 4, 5, 6], &[3, 4], false, false),
        ("wiegand::rx(26)", wiegand::rx(26), &[3, 4], &[], false, false),
        ("xy2::tx(15)", xy2::tx(15), &[15], &[], false, false),    ];
    for (name, program, expected, after_wait, data_dependent, computed_jump) in &list {
        check(name, program, expected, after_wait, *data_dependent);
        assert_eq!(Timing::from_program(program).computed_jump, *computed_jump, "{name}: jumps through pc");
    }
}

mod broken {
    use ferisc::prelude::*;

    /// `uart::tx` with its data bits one step too long.
    #[program(out_count = 1, set_count = 1)]
    pub fn uart_tx_late() {
        loop {
            pull();
            set(pins, 0).delay(6);
            x = 7;
            for _ in 0..=x {
                shift_out(pins, 1).delay(7);
            }
            set(pins, 1).delay(6);
        }
    }

    /// `uart::tx` with its data bits one step too long, through a value the
    /// macro cannot follow (`black_box`): checked when built.
    #[program(out_count = 1, set_count = 1, timing(steps = [steps_per_bit]))]
    pub fn uart_tx_late_by(steps_per_bit: u8) {
        let late = std::hint::black_box(steps_per_bit);
        loop {
            pull();
            set(pins, 0).delay(steps_per_bit - 1);
            x = 7;
            for _ in 0..=x {
                shift_out(pins, 1).delay(late);
            }
            set(pins, 1).delay(steps_per_bit - 1);
        }
    }

    /// A bit whose two branches differ by a step.
    #[program(out_count = 1, set_count = 1)]
    pub fn uneven_branches() {
        loop {
            shift_out(x, 1);
            if x == 0 {
                set(pins, 0).delay(3);
            } else {
                set(pins, 1).delay(4);
            }
        }
    }
}

#[test]
fn late_edges_are_caught() {
    let t = Timing::from_program(&broken::uart_tx_late());
    assert_eq!(t.intervals, [8, 9].into(), "the data bits are 9 steps, the start and stop bits 8");
    let t = Timing::from_program(&broken::uneven_branches());
    assert!(t.intervals.len() > 1, "{:?}", t.intervals);
}

/// The loader refuses a program whose timing breaks its contract, and says
/// where: a data bit one step late, a branch one step longer than its
/// twin, a delay loop where the protocol has none.
#[test]
fn late_programs_are_refused() {
    let uart = Contract::new(&[8]);
    uart.certify(&uart::tx(8)).expect("uart::tx(8) keeps 8 steps a bit");
    let refusal = uart.certify(&broken::uart_tx_late()).expect_err("a late data bit");
    assert!(matches!(refusal.violations[..], [Violation::Interval { steps: 9, .. }]), "{refusal}");
    assert!(refusal.to_string().contains("9 steps apart"), "{refusal}");

    // Its bits are 6 steps on one branch, 8 on the other.
    let refusal = Contract::new(&[6]).certify(&broken::uneven_branches()).expect_err("uneven branches");
    assert!(matches!(refusal.violations[..], [Violation::Interval { steps: 8, .. }]), "{refusal}");

    // A busy wait counted by Y: refused unless the protocol has gaps set by data.
    let sda = sda2506::writer(4, 2);
    let contract = Contract::new(&[1, 2, 4, 22]);
    let refusal = contract.certify(&sda).expect_err("a data-set gap");
    assert!(matches!(refusal.violations[..], [Violation::DataDependent { .. }]), "{refusal}");
    contract.data_dependent().certify(&sda).expect("with data-set gaps");

    // A jump table is refused without the waiver.
    let refusal = Contract::new(&[]).certify(&quadrature::counter()).expect_err("computed jump");
    assert!(refusal.violations.iter().any(|v| matches!(v, Violation::ComputedJump { .. })), "{refusal}");
}

/// Every program declares its contract in `#[program(timing(..))]`, and
/// the macro checks it while the crate compiles, for the parameter values
/// it sweeps (the values its `assert!`s name, at most 1,024 sets): a late
/// path is a compile error at its statement. The count of sets it checked
/// is kept in a hidden constant; 0 means the macro could not build the
/// program on its own (a computed table, a parameter of another type, a
/// value from a function), which is then checked each time it is built.
#[test]
fn contracts_are_checked_at_compile_time() {
    let checked = [
        ("ac97::link", ac97::__FERISC_TIMING_CHECKED_LINK),
        ("arinc429::tx", arinc429::__FERISC_TIMING_CHECKED_TX),
        ("aud::trace", aud::__FERISC_TIMING_CHECKED_TRACE),
        ("biss::read", biss::__FERISC_TIMING_CHECKED_READ),
        ("bmc::rx", bmc::__FERISC_TIMING_CHECKED_RX),
        ("caliper::tx", caliper::__FERISC_TIMING_CHECKED_TX),
        ("can::tx", can::__FERISC_TIMING_CHECKED_TX),
        ("can::rx", can::__FERISC_TIMING_CHECKED_RX),
        ("can_fd::tx", can_fd::__FERISC_TIMING_CHECKED_TX),
        ("can_fd::rx", can_fd::__FERISC_TIMING_CHECKED_RX),
        ("can_fd::checker", can_fd::__FERISC_TIMING_CHECKED_CHECKER),
        ("cec::initiator", cec::__FERISC_TIMING_CHECKED_INITIATOR),
        ("clock::square", clock::__FERISC_TIMING_CHECKED_SQUARE),
        ("clock::burst", clock::__FERISC_TIMING_CHECKED_BURST),
        ("dali::tx", dali::__FERISC_TIMING_CHECKED_TX),
        ("dali::rx", dali::__FERISC_TIMING_CHECKED_RX),
        ("dcc::tx", dcc::__FERISC_TIMING_CHECKED_TX),
        ("dht::read", dht::__FERISC_TIMING_CHECKED_READ),
        ("dmx512::tx", dmx512::__FERISC_TIMING_CHECKED_TX),
        ("dmx512::rx", dmx512::__FERISC_TIMING_CHECKED_RX),
        ("dshot::tx", dshot::__FERISC_TIMING_CHECKED_TX),
        ("dsi::tx", dsi::__FERISC_TIMING_CHECKED_TX),
        ("ethernet::tx", ethernet::__FERISC_TIMING_CHECKED_TX),
        ("ethernet::rx", ethernet::__FERISC_TIMING_CHECKED_RX),
        ("flexray::tx", flexray::__FERISC_TIMING_CHECKED_TX),
        ("flexray::rx", flexray::__FERISC_TIMING_CHECKED_RX),
        ("hd44780::write", hd44780::__FERISC_TIMING_CHECKED_WRITE),
        ("hdlc::tx", hdlc::__FERISC_TIMING_CHECKED_TX),
        ("hx711::read", hx711::__FERISC_TIMING_CHECKED_READ),
        ("i2c::controller", i2c::__FERISC_TIMING_CHECKED_CONTROLLER),
        ("i2c::monitor", i2c::__FERISC_TIMING_CHECKED_MONITOR),
        ("i2c::target", i2c::__FERISC_TIMING_CHECKED_TARGET),
        ("i2s::tx", i2s::__FERISC_TIMING_CHECKED_TX),
        ("i2s::rx", i2s::__FERISC_TIMING_CHECKED_RX),
        ("iec::controller", iec::__FERISC_TIMING_CHECKED_CONTROLLER),
        ("ir::tx", ir::__FERISC_TIMING_CHECKED_TX),
        ("iso14443a::reader_tx", iso14443a::__FERISC_TIMING_CHECKED_READER_TX),
        ("iso7816::reader", iso7816::__FERISC_TIMING_CHECKED_READER),
        ("j1850::tx", j1850::__FERISC_TIMING_CHECKED_TX),
        ("j1850::rx", j1850::__FERISC_TIMING_CHECKED_RX),
        ("joybus::host", joybus::__FERISC_TIMING_CHECKED_HOST),
        ("jtag::probe", jtag::__FERISC_TIMING_CHECKED_PROBE),
        ("lin::tx", lin::__FERISC_TIMING_CHECKED_TX),
        ("manchester::tx", manchester::__FERISC_TIMING_CHECKED_TX),
        ("manchester::rx", manchester::__FERISC_TIMING_CHECKED_RX),
        ("maple::host_tx", maple::__FERISC_TIMING_CHECKED_HOST_TX),
        ("mdio::controller", mdio::__FERISC_TIMING_CHECKED_CONTROLLER),
        ("microwire::master", microwire::__FERISC_TIMING_CHECKED_MASTER),
        ("mil1553::tx", mil1553::__FERISC_TIMING_CHECKED_TX),
        ("mil1553::rx", mil1553::__FERISC_TIMING_CHECKED_RX),
        ("nec::rx", nec::__FERISC_TIMING_CHECKED_RX),
        ("nes::read", nes::__FERISC_TIMING_CHECKED_READ),
        ("onewire::controller", onewire::__FERISC_TIMING_CHECKED_CONTROLLER),
        ("ook::encoder", ook::__FERISC_TIMING_CHECKED_ENCODER),
        ("parallel::out", parallel::__FERISC_TIMING_CHECKED_OUT),
        ("parallel::capture", parallel::__FERISC_TIMING_CHECKED_CAPTURE),
        ("parallel::i8080", parallel::__FERISC_TIMING_CHECKED_I8080),
        ("pdi::programmer", pdi::__FERISC_TIMING_CHECKED_PROGRAMMER),
        ("pdm::mic", pdm::__FERISC_TIMING_CHECKED_MIC),
        ("pdm::out", pdm::__FERISC_TIMING_CHECKED_OUT),
        ("pjdl::tx", pjdl::__FERISC_TIMING_CHECKED_TX),
        ("ppm::tx", ppm::__FERISC_TIMING_CHECKED_TX),
        ("ps2::rx", ps2::__FERISC_TIMING_CHECKED_RX),
        ("ps2::host_tx", ps2::__FERISC_TIMING_CHECKED_HOST_TX),
        ("pulse::high_width", pulse::__FERISC_TIMING_CHECKED_HIGH_WIDTH),
        ("pulse::ranger", pulse::__FERISC_TIMING_CHECKED_RANGER),
        ("pulse::levels", pulse::__FERISC_TIMING_CHECKED_LEVELS),
        ("pulse::period", pulse::__FERISC_TIMING_CHECKED_PERIOD),
        ("pwm::out", pwm::__FERISC_TIMING_CHECKED_OUT),
        ("qspi::read", qspi::__FERISC_TIMING_CHECKED_READ),
        ("quadrature::counter", quadrature::__FERISC_TIMING_CHECKED_COUNTER),
        ("rfid::field", rfid::__FERISC_TIMING_CHECKED_FIELD),
        ("rs485::tx", rs485::__FERISC_TIMING_CHECKED_TX),
        ("sbus::rx", sbus::__FERISC_TIMING_CHECKED_RX),
        ("sbus::tx", sbus::__FERISC_TIMING_CHECKED_TX),
        ("sd::bus", sd::__FERISC_TIMING_CHECKED_BUS),
        ("sda2506::writer", sda2506::__FERISC_TIMING_CHECKED_WRITER),
        ("sdi12::tx", sdi12::__FERISC_TIMING_CHECKED_TX),
        ("sdi12::rx", sdi12::__FERISC_TIMING_CHECKED_RX),
        ("sdq::tx", sdq::__FERISC_TIMING_CHECKED_TX),
        ("sensing::sigma_delta", sensing::__FERISC_TIMING_CHECKED_SIGMA_DELTA),
        ("sensing::touch", sensing::__FERISC_TIMING_CHECKED_TOUCH),
        ("sensing::keypad", sensing::__FERISC_TIMING_CHECKED_KEYPAD),
        ("sent::tx", sent::__FERISC_TIMING_CHECKED_TX),
        ("shift_register::out", shift_register::__FERISC_TIMING_CHECKED_OUT),
        ("shift_register::input", shift_register::__FERISC_TIMING_CHECKED_INPUT),
        ("spdif::tx", spdif::__FERISC_TIMING_CHECKED_TX),
        ("spi::master", spi::__FERISC_TIMING_CHECKED_MASTER),
        ("spi::target", spi::__FERISC_TIMING_CHECKED_TARGET),
        ("spi::select", spi::__FERISC_TIMING_CHECKED_SELECT),
        ("spi::master_mode", spi::__FERISC_TIMING_CHECKED_MASTER_MODE),
        ("ssi::read", ssi::__FERISC_TIMING_CHECKED_READ),
        ("st7735::write", st7735::__FERISC_TIMING_CHECKED_WRITE),
        ("stepper::steps", stepper::__FERISC_TIMING_CHECKED_STEPS),
        ("swd::probe", swd::__FERISC_TIMING_CHECKED_PROBE),
        ("tdm::tx", tdm::__FERISC_TIMING_CHECKED_TX),
        ("timed::stamp_edges", timed::__FERISC_TIMING_CHECKED_STAMP_EDGES),
        ("timed::pulse_at", timed::__FERISC_TIMING_CHECKED_PULSE_AT),
        ("timed::pins_at", timed::__FERISC_TIMING_CHECKED_PINS_AT),
        ("timed::uart_tx_at", timed::__FERISC_TIMING_CHECKED_UART_TX_AT),
        ("uart::tx", uart::__FERISC_TIMING_CHECKED_TX),
        ("uart::rx", uart::__FERISC_TIMING_CHECKED_RX),
        ("uart::tx_frame", uart::__FERISC_TIMING_CHECKED_TX_FRAME),
        ("uart::rx_frame", uart::__FERISC_TIMING_CHECKED_RX_FRAME),
        ("usb::rx", usb::__FERISC_TIMING_CHECKED_RX),
        ("usb::half_duplex", usb::__FERISC_TIMING_CHECKED_HALF_DUPLEX),
        ("wiegand::rx", wiegand::__FERISC_TIMING_CHECKED_RX),
        ("wiegand::tx", wiegand::__FERISC_TIMING_CHECKED_TX),
        ("ws2812::tx", ws2812::__FERISC_TIMING_CHECKED_TX),
        ("ws2812::tx_rgbw", ws2812::__FERISC_TIMING_CHECKED_TX_RGBW),
        ("xy2::tx", xy2::__FERISC_TIMING_CHECKED_TX),
        ("z80::bus", z80::__FERISC_TIMING_CHECKED_BUS),
    ];
    let build_time_only = ["ethernet::tx", "parallel::capture", "quadrature::counter"];
    for (name, sets) in checked {
        if build_time_only.contains(&name) {
            assert_eq!(sets, 0, "{name}");
        } else {
            assert!(sets > 0, "{name}: no parameter set checked at compile time");
        }
    }
    let total: usize = checked.iter().map(|(_, n)| n).sum();
    eprintln!("{} programs, {total} parameter sets checked at compile time", checked.len());
    // 108 protocol programs and the 4 of the shared clock (`timed`).
    assert_eq!(checked.len(), 112);
}

/// The passive listeners of `host/identify.py`: they drive nothing, so
/// their contract is where they sample. The UART one reads the first bit
/// 1.5 bits after the start bit's edge, the 1-Wire one 15 us after the bus
/// falls; the others follow a clock line or the line coder.
#[test]
fn listeners() {
    check("listen::relay", &listen::relay(0), &[], &[], false);
    check("listen::changes", &listen::changes(), &[3, 4], &[], false);
    for bits in 7..=9 {
        check("listen::uart", &listen::uart(bits, 0), &[2, 3, 4, 8, 12], &[12], false);
    }
    for offset in 1..=15 {
        check("listen::i2c", &listen::i2c(offset, 0), &[1], &[1], false);
        check("listen::spi", &listen::spi(true, offset, 16 - offset), &[1], &[1], false);
        check("listen::spi", &listen::spi(false, offset, 16 - offset), &[1], &[1], false);
    }
    // SCK must stay 7 steps at each level to be seen.
    check("listen::spi_frames", &listen::spi_frames(false), &[1, 2, 3, 4, 5, 6], &[], false);
    check("listen::spi_frames", &listen::spi_frames(true), &[1, 2, 3, 4, 6, 7], &[], false);
    check("listen::onewire", &listen::onewire(), &[3, 4, 5, 60], &[60], false);
    for sm in 0..=3 {
        check("listen::can", &listen::can(sm), &[1, 2, 4, 5], &[2], false);
    }
    // None of them has a pin to drive.
    for program in [listen::relay(0), listen::changes(), listen::uart(8, 0), listen::i2c(1, 0), listen::spi(true, 1, 2), listen::spi_frames(true), listen::onewire(), listen::can(0)] {
        assert_eq!((program.config.out_count, program.config.set_count, program.side_count), (0, 0, 0), "{program}");
    }
}

/// A program built with values the macro did not sweep is still checked
/// against its contract, when it is built.
#[test]
#[should_panic(expected = "breaks its timing contract")]
fn late_programs_are_refused_when_built() {
    let _ = broken::uart_tx_late_by(8);
}
