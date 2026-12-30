//! Reference for arm_tpiu: 500 ns steps; a frame is 4 words, bytes least
//! significant first; the sync packet is kept in ISR.
use ferisc::config::Pins;
use ferisc::prelude::*;

pub const CLKDIV: u32 = 29;
pub fn pins() -> Pins {
    Pins { out_base: 8, set_base: 8, ..Pins::default() }
}
#[fragment]
fn send_word() {
    loop {
        set(pins, 0);
        x = 7;
        for _ in 0..=x {
            shift_out(pins, 1);
        }
        set(pins, 1);
        if osr_empty() {
            break;
        }
    }
}
#[program(out_count = 1, set_count = 1, shift(out_right = true, in_right = true), timing(steps = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12], after_wait = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10], data_dependent))]
pub fn tpiu(sync: bool) {
    loop {
        if sync {
            x = status;
        } else {
            x = null;
        }
        if x != 0 {
            osr = isr;
            send_word();
        } else {
            y = 3;
            for _ in 0..=y {
                pull();
                send_word();
            }
        }
    }
}
pub fn program() -> Program {
    tpiu(true)
}
pub fn init() -> Vec<u16> {
    vec![instr!(set(pins, 1)), instr!(set(pindirs, 1)), instr!(isr = !null), instr!(shift_in(null, 1))]
}

/// The 16-byte frames carrying `data`, each a (source ID, byte) pair. The
/// frame is padded with the null source (ID 0).
pub fn frame_bytes(data: &[(u8, u8)]) -> Vec<[u8; 16]> {
    let mut frames = Vec::new();
    let mut cur = 0u8; // the ID in force
    let mut k = 0;
    let id_at = |k: usize| data.get(k).map_or(0, |x| x.0);
    while k < data.len() {
        let mut f = [0u8; 16];
        let mut aux = 0u8;
        let mut slot = 0;
        while slot < 15 {
            if slot % 2 == 1 {
                // Odd slots are data of the ID in force.
                if k < data.len() {
                    assert_eq!(data[k].0, cur);
                    f[slot] = data[k].1;
                    k += 1;
                }
            } else if id_at(k) != cur {
                f[slot] = id_at(k) << 1 | 1;
                cur = id_at(k);
            } else if k >= data.len() {
                // Null source, nothing to send.
            } else if slot < 14 && id_at(k + 1) != cur {
                // The next item has another ID: a delayed change, then this
                // byte in the odd slot.
                f[slot] = id_at(k + 1) << 1 | 1;
                aux |= 1 << (slot / 2);
                f[slot + 1] = data[k].1;
                k += 1;
                cur = id_at(k);
                slot += 1;
            } else {
                f[slot] = data[k].1 & 0xFE;
                aux |= (data[k].1 & 1) << (slot / 2);
                k += 1;
            }
            slot += 1;
        }
        f[15] = aux;
        frames.push(f);
    }
    frames
}
pub fn frames(data: &[(u8, u8)]) -> Vec<u32> {
    frame_bytes(data).iter().flat_map(|f| f.chunks(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect::<Vec<_>>()).collect()
}
