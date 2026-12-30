//! Reference for adb: 2.5 us steps. The host turns a transaction into the
//! line direction of every 5 us slot (1 = pull low), 32 to a word, after a
//! header word (bit 0: a Talk; bits 31:1: slots - 1); a Talk then gives the
//! answer timeout in steps. The program samples the answer 50 us after each
//! falling edge.
use ferisc::config::Pins;
use ferisc::prelude::*;

pub const CLKDIV: u32 = 149;
pub fn pins() -> Pins {
    Pins { out_base: 0, set_base: 0, in_base: 0, ..Pins::default() }
}
#[program(wait_timeout, out_count = 1, set_count = 1, shift(out_right = true, in_right = false, autopull, pull_threshold = 32), timing(steps = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 20], after_wait = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 20, 21, 22, 23], data_dependent))]
pub fn host(slot: u8) {
    assert!([1, 2].contains(&slot));
    loop {
        pull();
        shift_out(x, 1);
        shift_out(y, 31);
        isr = null;
        shift_in(x, 1);
        for _ in 0..=y {
            shift_out(pindirs, 1).delay(slot - 1);
        }
        set(pindirs, 0);
        x = isr;
        if x != 0 {
            pull();
            x = osr;
            wait(pin(0) == 0);
            isr = null;
            if x != 0 {
                x = 1;
                shift_in(x, 1);
                y = 15;
                for _ in 0..=y {
                    x = 31;
                    wait(pin(0) == 1);
                    x = 31;
                    wait(pin(0) == 0);
                    nop().delay(18);
                    shift_in(pins, 1);
                }
                x = 31;
                wait(pin(0) == 1);
            }
            push();
        }
    }
}
pub fn program() -> Program {
    host(1)
}
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 0)), instr!(set(pindirs, 0))]
}

/// The slots of a transaction: 400 us high, attention, sync, the command
/// and its stop bit; for a Listen also the data.
fn slots(command: u8, data: Option<u16>) -> Vec<bool> {
    let mut s = vec![false; 80];
    s.extend([true; 160]);
    s.extend([false; 13]);
    let mut cell = |s: &mut Vec<bool>, b: bool| {
        let low = if b { 7 } else { 13 };
        s.extend(std::iter::repeat_n(true, low));
        s.extend(std::iter::repeat_n(false, 20 - low));
    };
    for k in (0..8).rev() {
        cell(&mut s, command >> k & 1 == 1);
    }
    cell(&mut s, false);
    if let Some(d) = data {
        // The stop bit's high part, then 200 us after its low part.
        s.extend([false; 33]);
        cell(&mut s, true);
        for k in (0..16).rev() {
            cell(&mut s, d >> k & 1 == 1);
        }
        cell(&mut s, false);
    }
    s
}
fn words(talk: bool, s: &[bool]) -> Vec<u32> {
    let mut w = vec![u32::from(talk) | (s.len() as u32 - 1) << 1];
    for c in s.chunks(32) {
        w.push(c.iter().enumerate().fold(0, |v, (i, &d)| v | u32::from(d) << i));
    }
    w
}
pub fn talk(command: u8) -> Vec<u32> {
    let mut w = words(true, &slots(command, None));
    // Answer timeout: 300 us after the stop bit's low part, less its 35 us
    // high part already sent.
    w.push(106);
    w
}
pub fn listen(command: u8, data: u16) -> Vec<u32> {
    words(false, &slots(command, Some(data)))
}
pub fn answer(rx: &[u32]) -> Option<u16> {
    let w = *rx.first()?;
    (w >> 16 & 1 == 1).then_some(w as u16)
}
