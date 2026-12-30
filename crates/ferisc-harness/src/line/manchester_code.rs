//! Manchester code.

/// Manchester code as IEEE 802.3 defines it: each bit is two half-bit
/// levels, its complement then itself, so a one is a rising edge in the
/// middle of the bit and a zero a falling edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ManchesterCode;

impl ManchesterCode {
    /// Two half-bit levels for each of `bits`.
    pub fn encode(self, bits: &[bool]) -> Vec<bool> {
        bits.iter().flat_map(|&bit| [!bit, bit]).collect()
    }

    /// Bits of a line given as half-bit levels, or the index of the first
    /// bit whose two halves are equal. A lone half at the end is ignored.
    pub fn decode(self, halves: &[bool]) -> Result<Vec<bool>, usize> {
        let (pairs, _) = halves.as_chunks::<2>();
        match pairs.iter().position(|[first, second]| first == second) {
            Some(index) => Err(index),
            None => Ok(pairs.iter().map(|&[_, bit]| bit).collect()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BITS: [bool; 4] = [true, false, true, true];

    #[test]
    fn a_one_rises_and_a_zero_falls() {
        let line = ManchesterCode.encode(&[true, false]);
        assert_eq!(line, [false, true, true, false]);
    }

    #[test]
    fn decode_undoes_encode() {
        let line = ManchesterCode.encode(&BITS);
        assert_eq!(ManchesterCode.decode(&line), Ok(BITS.to_vec()));
    }

    #[test]
    fn a_bit_without_an_edge_is_found() {
        let mut line = ManchesterCode.encode(&BITS);
        line[5] = line[4];
        assert_eq!(ManchesterCode.decode(&line), Err(2));
    }
}
