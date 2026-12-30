//! The host's side of the SPI link.

/// The levels the host drives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HostPins {
    pub sck: bool,
    pub cs_n: bool,
    /// 0 or 1.
    pub mosi: u32,
}

impl HostPins {
    /// Bit 0 SCK, bit 1 CS, bit 2 MOSI.
    pub fn to_bits(self) -> u32 {
        u32::from(self.sck) | u32::from(self.cs_n) << 1 | (self.mosi & 1) << 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_line_has_its_bit() {
        let pins = HostPins {
            sck: true,
            cs_n: false,
            mosi: 1,
        };
        assert_eq!(pins.to_bits(), 0b101);
    }
}
