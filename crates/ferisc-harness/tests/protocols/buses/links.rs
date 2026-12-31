//! MDIO and SpaceWire.

use crate::bench::*;

#[test]
fn mdio_register_access() -> TestResult {
    use programs::mdio;
    let program = mdio::controller(3);
    let mut registers = [0u16; 32];
    registers[2] = 0x0022; // PHY identifier 1
    registers[3] = 0x1622;
    let phy = Rc::new(RefCell::new(MdioPhy::new(1, registers)));
    let model = phy.clone();
    Harness::with_chip(|mut h| {
        h.load(&program);
        let pins = Pins { out_base: 0, set_base: 0, in_base: 0, side_base: 8, ..Pins::default() };
        h.configure(0, &program, SmSetup { clkdiv: 1, pins });
        h.set_external(move |chip, _| model.borrow_mut().clock(chip));
        let mdc = h.record(|chip| chip.output(0));
        h.enable(1);
        let frames = [mdio::read(1, 2), mdio::read(1, 3), mdio::write(1, 4, 0x01E1), mdio::read(1, 4), mdio::read(7, 2)];
        for &w in &frames {
            h.write(Reg::txf(0), w);
        }
        h.ticks(frames.len() * 64 * 12 + 200);
        let words = h.read_words(0, frames.len());
        let got: Vec<Option<u16>> = words.iter().map(|&w| mdio::result(w)).collect();
        assert_eq!(got[..2], [Some(0x0022), Some(0x1622)], "PHY identifier");
        assert_eq!(got[3], Some(0x01E1), "the register written");
        assert_eq!(got[4], None, "no PHY at address 7");
        assert_eq!(phy.borrow().registers()[4], 0x01E1);
        assert_eq!(phy.borrow().frames().len(), frames.len());
        let write = MdioFrame { op: MdioFrame::WRITE, phy: 1, register: 4, data: 0x01E1 };
        assert_eq!(phy.borrow().frames()[2], write, "write frame");
        // MDC: 64 periods of 6 steps per frame, 3 high, 3 low.
        let r = runs(&mdc.borrow());
        let highs = r.iter().filter(|x| x.0).count();
        assert_eq!(highs, 64 * frames.len());
        assert!(r[1..r.len() - 1].iter().filter(|x| x.0).all(|x| x.1 >= 6), "MDC high for 3 steps or more");
        // Clause 45 frames: start 00.
        assert_eq!(!mdio::c45_address(2, 1, 0x1234) >> 28, 0b0000);
        assert_eq!(!mdio::c45_read(2, 1) >> 28, 0b0011);
    })
}

/// Records GPIO 9 next to `record`'s GPIO 8, at the same point of the
/// clock: chains a second monitor behind the first.
fn record_second(h: &mut Harness<'_>) -> Rc<RefCell<Vec<bool>>> {
    let samples = Rc::new(RefCell::new(Vec::new()));
    let sink = samples.clone();
    let mut first = h.replace_monitor(None).expect("a recording");
    h.set_monitor(move |chip, cycle| {
        first(chip, cycle);
        sink.borrow_mut().push(chip.output(1));
    });
    samples
}

#[test]
fn spacewire_data_strobe_link() -> TestResult {
    use programs::{parallel, spacewire, spacewire::Char};
    // D on GPIO 8, S on GPIO 9: 2 Mbit/s, 30 clocks a bit.
    let program = parallel::out(2, 30);
    let chars = [Char::Null, Char::Null, Char::Fct, Char::Data(0x00), Char::Data(0xA5), Char::Data(0xFF), Char::Eop, Char::Null, Char::Data(0x3C), Char::Eep, Char::Null];
    Harness::with_chip(|mut h| {
        h.load(&program);
        h.configure(0, &program, SmSetup { clkdiv: 0, pins: Pins { out_base: 8, ..Pins::default() } });
        let lines = h.record(|chip| chip.uo_out & 1 == 1);
        let strobe = record_second(&mut h);
        h.set_quad(true);
        let words = spacewire::words(&chars);
        h.write_burst(Reg::txf(0), &words[..words.len().min(8)]);
        h.enable(0b01);
        h.feed(0, &words[words.len().min(8)..], |_| {});
        h.ticks(16 * 30 * 9);
        // The receiver's view: D at every change of D xor S, which comes
        // exactly once a bit.
        let (d, s) = (lines.borrow(), strobe.borrow());
        let n = d.len().min(s.len());
        let mut bits = Vec::new();
        let mut changes = Vec::new();
        for t in 1..n {
            if (d[t] ^ s[t]) != (d[t - 1] ^ s[t - 1]) {
                bits.push(d[t]);
                changes.push(t);
            }
        }
        assert!(changes.windows(2).all(|w| w[1] - w[0] == 30), "D xor S changes every bit");
        assert_eq!(bits, spacewire::bits(&chars));
        assert_eq!(spacewire::decode(&bits), Some(chars.to_vec()));
        // A flipped bit is a parity error.
        let mut bad = bits.clone();
        bad[20] = !bad[20];
        assert_eq!(spacewire::decode(&bad), None);
    })
}
