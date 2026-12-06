//! Reference model of the line coder (docs/architecture.md): bit stuffing,
//! NRZI and the serial CRC, written the way the protocol documents describe
//! them and independent of the hardware's structure.

/// Line code of one direction of a link.
#[derive(Debug, Clone, Copy, Default)]
pub struct LineCode {
    pub nrzi: bool,
    pub stuff: Option<Stuff>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stuff {
    /// A bit of the opposite level after this many equal levels (CAN: 5).
    Equal(usize),
    /// A zero after this many ones (USB: 6, HDLC: 5).
    Ones(usize),
}

impl LineCode {
    pub const CAN: LineCode = LineCode {
        nrzi: false,
        stuff: Some(Stuff::Equal(5)),
    };
    pub const USB: LineCode = LineCode {
        nrzi: true,
        stuff: Some(Stuff::Ones(6)),
    };
    pub const HDLC: LineCode = LineCode {
        nrzi: false,
        stuff: Some(Stuff::Ones(5)),
    };

    /// Line levels for `bits`, starting from an idle line at `idle`.
    pub fn encode(self, bits: &[bool], idle: bool) -> Vec<bool> {
        let mut line = Vec::new();
        let mut level = idle;
        let mut run = 0;
        for &bit in bits {
            let next = if self.nrzi { level == bit } else { bit };
            match self.stuff {
                Some(Stuff::Equal(_)) => run = if run > 0 && next == level { run + 1 } else { 1 },
                Some(Stuff::Ones(_)) => run = if bit { run + 1 } else { 0 },
                None => {}
            }
            level = next;
            line.push(level);
            match self.stuff {
                Some(Stuff::Equal(n)) if run == n => {
                    level = !level;
                    line.push(level);
                    run = 1;
                }
                Some(Stuff::Ones(n)) if run == n => {
                    // A zero data bit: a transition with NRZI, a low level without.
                    level = if self.nrzi { !level } else { false };
                    line.push(level);
                    run = 0;
                }
                _ => {}
            }
        }
        line
    }

    /// Data bits of a line that carries `count` of them, starting from an
    /// idle line at `idle`. Returns the bits and the number of levels used,
    /// or the index of the level that broke the stuffing rule.
    pub fn decode(
        self,
        line: &[bool],
        count: usize,
        idle: bool,
    ) -> Result<(Vec<bool>, usize), usize> {
        let mut bits = Vec::new();
        let mut level = idle;
        let mut run = 0;
        let mut used = 0;
        let mut levels = line.iter().copied().enumerate();
        while bits.len() < count {
            let Some((index, next)) = levels.next() else {
                break;
            };
            used = index + 1;
            let bit = if self.nrzi { next == level } else { next };
            match self.stuff {
                Some(Stuff::Equal(_)) => run = if run > 0 && next == level { run + 1 } else { 1 },
                Some(Stuff::Ones(_)) => run = if bit { run + 1 } else { 0 },
                None => {}
            }
            level = next;
            bits.push(bit);
            let expected = match self.stuff {
                Some(Stuff::Equal(n)) if run == n => Some((!level, 1)),
                Some(Stuff::Ones(n)) if run == n => {
                    Some((if self.nrzi { !level } else { false }, 0))
                }
                _ => None,
            };
            if let Some((stuff_level, next_run)) = expected {
                let Some((index, next)) = levels.next() else {
                    break;
                };
                if next != stuff_level {
                    return Err(index);
                }
                used = index + 1;
                level = next;
                run = next_run;
            }
        }
        Ok((bits, used))
    }
}

/// Manchester code as IEEE 802.3 defines it: each bit is two half-bit
/// levels, its complement then itself, so a one is a rising edge in the
/// middle of the bit and a zero a falling edge.
pub fn manchester_encode(bits: &[bool]) -> Vec<bool> {
    bits.iter().flat_map(|&bit| [!bit, bit]).collect()
}

/// Bits of a Manchester line given as half-bit levels, or the index of the
/// first bit whose two halves are equal (no transition in its middle).
pub fn manchester_decode(halves: &[bool]) -> Result<Vec<bool>, usize> {
    halves
        .as_chunks::<2>()
        .0
        .iter()
        .enumerate()
        .map(|(index, pair)| {
            if pair[0] != pair[1] {
                Ok(pair[1])
            } else {
                Err(index)
            }
        })
        .collect()
}

/// Bit-serial CRC of up to 16 bits: `poly` without its leading term, `width`
/// bits wide, register starting at `init`, bits fed in the order given.
pub fn crc(width: u32, poly: u16, init: u16, bits: &[bool]) -> u16 {
    crc_wide(width, u32::from(poly), u32::from(init), bits) as u16
}

/// `crc` for up to 32 bits.
pub fn crc_wide(width: u32, poly: u32, init: u32, bits: &[bool]) -> u32 {
    let top = 1u64 << (width - 1);
    let mask = (1u64 << width) - 1;
    let mut reg = u64::from(init);
    for &bit in bits {
        let feedback = (reg & top != 0) != bit;
        reg = (reg << 1) & mask;
        if feedback {
            reg ^= u64::from(poly);
        }
    }
    reg as u32
}

/// IEEE 802.3 CRC-32 polynomial without its leading term.
pub const CRC32_POLY: u32 = 0x04C1_1DB7;

/// Bits of `value`, most significant of `width` first.
pub fn msb_first(value: u32, width: u32) -> Vec<bool> {
    (0..width).rev().map(|i| (value >> i) & 1 == 1).collect()
}

/// Bits of `bytes`, least significant bit of each byte first.
pub fn lsb_first(bytes: &[u8]) -> Vec<bool> {
    bytes
        .iter()
        .flat_map(|&b| (0..8).map(move |i| (b >> i) & 1 == 1))
        .collect()
}

/// Bits of `bytes`, most significant bit of each byte first.
pub fn bytes_msb_first(bytes: &[u8]) -> Vec<bool> {
    bytes
        .iter()
        .flat_map(|&b| (0..8).rev().map(move |i| (b >> i) & 1 == 1))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bits(text: &str) -> Vec<bool> {
        text.chars()
            .filter(|c| !c.is_whitespace())
            .map(|c| c == '1')
            .collect()
    }

    #[test]
    fn manchester_follows_ieee_802_3() {
        // 802.3: a one is low then high, a zero high then low.
        assert_eq!(manchester_encode(&bits("10")), bits("0110"));
        let data = bits("1011 0010 1110 0001");
        assert_eq!(
            manchester_decode(&manchester_encode(&data)),
            Ok(data.clone())
        );
        let mut line = manchester_encode(&data);
        line[9] = line[8];
        assert_eq!(manchester_decode(&line), Err(4));
    }

    #[test]
    fn crc_check_values() {
        // Catalogue check values over the ASCII string "123456789".
        let text = b"123456789";
        // CRC-15/CAN: MSB first, no inversion.
        assert_eq!(crc(15, 0x4599, 0, &bytes_msb_first(text)), 0x059E);
        // CRC-16/USB: LSB first, register starts at ones, sent inverted and
        // highest term first, which the catalogue shows bit-reversed.
        let usb = crc(16, 0x8005, 0xFFFF, &lsb_first(text));
        assert_eq!((!usb).reverse_bits(), 0xB4C8);
        // CRC-16/X-25 (HDLC), same conventions.
        let hdlc = crc(16, 0x1021, 0xFFFF, &lsb_first(text));
        assert_eq!((!hdlc).reverse_bits(), 0x906E);
        // CRC-32 of 802.3 (and zip): LSB first, register starts at ones,
        // sent inverted, highest term first: as a reflected number, 0xCBF43926.
        let reg = crc_wide(32, CRC32_POLY, 0xFFFF_FFFF, &lsb_first(text));
        assert_eq!((!reg).reverse_bits(), 0xCBF4_3926);
        // CRC-5/USB over the 11 token bits of address 0x15, endpoint 0xE:
        // the USB specification's example gives 0x17.
        let token = bits("10101000 111");
        assert_eq!(!crc(5, 0x05, 0x1F, &token) & 0x1F, 0b10111);
    }

    #[test]
    fn can_stuffing() {
        let code = LineCode::CAN;
        // Five equal levels take a stuff bit, which starts the next run.
        assert_eq!(
            code.encode(&bits("00000 0000 1"), true),
            bits("00000 1 0000 1")
        );
        assert_eq!(
            code.encode(&bits("11111 0000 1111 0"), true),
            bits("11111 0 0000 1 1111 0 0")
        );
        // A run that ends the stream still gets its stuff bit.
        assert_eq!(code.encode(&bits("0 11111"), true), bits("0 11111 0"));
        let line = bits("11111 0 0000 1 1111 0 0");
        assert_eq!(
            code.decode(&line, 14, true),
            Ok((bits("11111 0000 1111 0"), 17))
        );
        assert_eq!(code.decode(&bits("000000"), 6, true), Err(5));
    }

    #[test]
    fn usb_nrzi_stuffing() {
        let code = LineCode::USB;
        // SYNC 00000001 from idle J (high here) is KJKJKJKK.
        assert_eq!(code.encode(&bits("00000001"), true), bits("01010100"));
        // Six ones hold the level, then a stuffed zero toggles it.
        assert_eq!(code.encode(&bits("0 111111 1"), true), bits("0 000000 1 1"));
        let line = code.encode(&bits("0111111 1101 111111"), true);
        assert_eq!(line.len(), 19);
        assert_eq!(
            code.decode(&line, 17, true),
            Ok((bits("0111111 1101 111111"), 19))
        );
        // Seven levels without a transition break the rule.
        assert_eq!(code.decode(&bits("0 0000000"), 8, true), Err(7));
    }
}
