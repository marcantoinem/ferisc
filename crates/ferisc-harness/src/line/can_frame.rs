//! A frame of the CAN bus.

use super::BitOrder;

/// A classical data frame with an 11-bit identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanFrame {
    pub id: u16,
    /// Up to 8 bytes.
    pub data: Vec<u8>,
}

impl CanFrame {
    /// The bits from start of frame to the end of the data, before stuffing:
    /// what the CRC covers.
    pub fn to_bits(&self) -> Vec<bool> {
        let order = BitOrder::MsbFirst;
        // RTR, IDE and r0 are dominant.
        let control = self.data.len() as u32;
        [
            order.to_word_bits(u32::from(self.id), 12),
            order.to_word_bits(control, 7),
            order.to_bits(&self.data),
        ]
        .concat()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_are_in_the_order_of_the_standard() {
        let frame = CanFrame {
            id: 0x123,
            data: vec![0xA5],
        };
        let bits: String = frame
            .to_bits()
            .iter()
            .map(|&b| if b { '1' } else { '0' })
            .collect();
        // Start, identifier, RTR IDE r0, DLC, data.
        assert_eq!(
            bits,
            ["0", "00100100011", "000", "0001", "10100101"].concat()
        );
    }
}
