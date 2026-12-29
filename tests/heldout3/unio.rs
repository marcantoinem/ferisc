//! UNI/O master: an 11AA02-like EEPROM model on SCIO (GPIO 0, open drain).

use super::*;

pub struct Host {
    pub read: fn(u16, u8) -> Vec<u32>,
    pub bytes: fn(&[u32]) -> Option<Vec<u8>>,
}

fn memory() -> Vec<u8> {
    (0..256u32).map(|i| (i * 7 + 3) as u8).collect()
}

/// Who drives each bit of a slot (10 bits: 8 data, MAK, SAK).
#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Standby,
    Header,
    Bits,
}

/// Reads: (address, count, SAK of byte slot k dropped by the model).
const READS: [(u16, u8, Option<usize>); 3] = [(0x0010, 4, None), (0x00F0, 16, None), (0x0042, 2, Some(3))];

pub fn judge(entry: &Entry, host: Host) -> Verdict {
    run(|h| {
        let fault: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
        let err = fault.clone();
        let mem = memory();
        let model_mem = mem.clone();
        let mut phase = Phase::Standby;
        let mut prev = true;
        let mut high_since = 0u64;
        let mut low_since = 0u64;
        let mut g0 = 0u64; // start of bit 0 of the header byte
        let mut period = 0u64;
        let mut halves: Vec<bool> = Vec::new(); // sampled levels of master halves of the current bit
        let mut bit_values: Vec<bool> = Vec::new(); // decoded bits of the current slot
        let mut slot = 0usize;
        let mut bit = 0usize; // in the slot
        let mut last_mak = true;
        let mut addr = 0u16;
        let mut cmd: Vec<u8> = Vec::new();
        let mut n_read = 0usize;
        let mut transaction = 0usize;
        let mut slave_low = false;
        let mut armed = false;
        h.external = Some(Box::new(move |chip, t| {
            let mut fail = |m: String| {
                if err.borrow().is_none() {
                    *err.borrow_mut() = Some(m);
                }
            };
            let host_low = chip.uio_oe & 1 == 1 && chip.uio_out & 1 == 0;
            let was = armed;
            armed |= !host_low;
            let line = !(host_low || slave_low);
            if was {
                match phase {
                    Phase::Standby => {
                        if prev && !line {
                            if t - high_since < 600 * US as u64 {
                                fail(format!("standby high for only {} before {}", us((t - high_since) as usize), us(t as usize)));
                            }
                            low_since = t;
                            phase = Phase::Header;
                        }
                    }
                    Phase::Header => {
                        if line && !prev {
                            let low = t - low_since;
                            if !(5 * US as u64..=10 * US as u64).contains(&low) {
                                fail(format!("start header low for {}", us(low as usize)));
                            }
                            g0 = t;
                            period = 0;
                        }
                        if !line && prev && g0 > 0 && period == 0 {
                            // Mid edge of bit 7 of 0x55 (a 0): T/2 after g0.
                            period = 2 * (t - g0);
                            if !(19 * US as u64..=21 * US as u64).contains(&period) {
                                fail(format!("bit period of {}", us(period as usize)));
                            }
                            phase = Phase::Bits;
                            slot = 0;
                            bit = 0;
                            // The first half of bit 0 was high since g0.
                            halves = vec![true];
                            bit_values.clear();
                            cmd.clear();
                            n_read = 0;
                            last_mak = true;
                        }
                    }
                    Phase::Bits => {
                        let since = t - g0;
                        let k = (since / period) as usize; // bit number in the transaction
                        let ph = since % period;
                        let (s, b) = (k / 10, k % 10);
                        if (s, b) != (slot, bit) {
                            // The bit (slot, bit) is over: decode it.
                            let master = b_is_master(slot, bit);
                            if master {
                                if halves.len() == 2 && halves[0] != halves[1] {
                                    bit_values.push(halves[1]);
                                } else {
                                    fail(format!("not a Manchester bit at slot {slot} bit {bit} ({}): {halves:?}", us(t as usize)));
                                    bit_values.push(false);
                                }
                            }
                            if bit == 8 {
                                last_mak = *bit_values.last().unwrap_or(&false);
                                if slot >= 5 {
                                    // A data byte: MAK 0 ends the read.
                                }
                            }
                            if bit == 9 {
                                // End of a slot.
                                if slot < 5 {
                                    let v = bit_values[..8].iter().fold(0u8, |a, &x| a << 1 | u8::from(x));
                                    cmd.push(v);
                                    if !last_mak {
                                        fail(format!("MAK 0 after command byte {slot}"));
                                    }
                                    if slot == 4 {
                                        let want = [0x55, 0xA0, 0x03];
                                        if cmd[..3] != want {
                                            fail(format!("command bytes {:02x?}", cmd));
                                        }
                                        addr = u16::from(cmd[3]) << 8 | u16::from(cmd[4]);
                                    }
                                } else {
                                    n_read += 1;
                                    if !last_mak {
                                        phase = Phase::Standby;
                                        transaction += 1;
                                        high_since = t;
                                    }
                                }
                                bit_values.clear();
                            }
                            slot = s;
                            bit = b;
                            halves.clear();
                        }
                        if phase == Phase::Bits {
                            let quarter = period / 4;
                            if b_is_master(slot, bit) {
                                slave_low = false;
                                if ph == quarter || ph == 3 * quarter {
                                    halves.push(line);
                                }
                                // No edge near the quarters.
                            } else {
                                if host_low {
                                    fail(format!("the master pulls SCIO at {} in slot {slot} bit {bit}", us(t as usize)));
                                }
                                // The slave's bits: data in slots >= 5 (bits 0..8), SAK at bit 9 of slots >= 1.
                                let value = if bit == 9 {
                                    let drop = READS[transaction % READS.len()].2 == Some(slot);
                                    if slot >= 1 && !drop { Some(true) } else { None }
                                } else {
                                    let a = addr as usize + n_read;
                                    Some(model_mem[a % 256] >> (7 - bit) & 1 == 1)
                                };
                                slave_low = match value {
                                    Some(v) => (ph < period / 2) == v,
                                    None => false,
                                };
                            }
                        }
                        if phase != Phase::Bits {
                            slave_low = false;
                        }
                    }
                }
                if line && !prev {
                    high_since = t;
                }
            }
            prev = !(host_low || slave_low);
            if !was {
                high_since = t;
            }
            chip.uio_in = (chip.uio_in & !1) | u8::from(prev);
        }));
        start(h, entry);
        let mut results = Vec::new();
        for &(a, n, _) in READS.iter() {
            let words = (host.read)(a, n);
            let rx = serve(h, &words, 30 * (6 + n as usize) * 20 * US + 800 * US);
            results.push((host.bytes)(&rx));
        }
        if let Some(m) = fault.borrow().clone() {
            return Err(m);
        }
        for (k, (&(a, n, drop), got)) in READS.iter().zip(results.iter()).enumerate() {
            let want = if drop.is_some() { None } else { Some(mem[a as usize..a as usize + n as usize].to_vec()) };
            check(*got == want, || format!("read {k}: {got:02x?}, expected {want:02x?}"))?;
        }
        Ok(())
    })
}

/// True if the master drives bit `bit` of byte slot `slot`.
fn b_is_master(slot: usize, bit: usize) -> bool {
    match bit {
        9 => false,
        8 => true,
        _ => slot < 5,
    }
}
