//! CRSF (Crossfire), the radio control link of ExpressLRS and TBS
//! receivers to flight controllers: frames on a UART at 420,000 baud 8N1
//! (`uart::tx(8)` and `uart::rx(8, irq)` at [`STEP_HZ`]), each
//! `0xC8, length, type, payload, CRC-8/DVB-S2`.

/// Address byte of frames to the flight controller.
pub const SYNC: u8 = 0xC8;
/// Frame types.
pub const RC_CHANNELS_PACKED: u8 = 0x16;
pub const LINK_STATISTICS: u8 = 0x14;
pub const BATTERY_SENSOR: u8 = 0x08;

/// Step rate of the UART programs for 420,000 baud at 8 steps per bit:
/// `ClockDivider::from_rates(60_000_000, STEP_HZ)` is 0x00DB0010 at 60 MHz
/// (17.86 clocks a step, exact on average).
pub const STEP_HZ: u64 = 420_000 * 8;

/// CRC-8/DVB-S2 (polynomial 0xD5) of a frame's type and payload.
pub fn crc8(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |mut crc, &b| {
        crc ^= b;
        for _ in 0..8 {
            crc = if crc & 0x80 != 0 { crc << 1 ^ 0xD5 } else { crc << 1 };
        }
        crc
    })
}

/// A frame of `kind` with `payload`.
pub fn frame(kind: u8, payload: &[u8]) -> Vec<u8> {
    let mut f = vec![SYNC, payload.len() as u8 + 2, kind];
    f.extend_from_slice(payload);
    f.push(crc8(&f[2..]));
    f
}

/// The RC channels frame: 16 channels of 11 bits (172 to 1811 for 988 to
/// 2012 us, 992 centre), packed least significant bit first.
pub fn rc_channels(channels: &[u16; 16]) -> Vec<u8> {
    let mut payload = vec![0u8; 22];
    for (i, &c) in channels.iter().enumerate() {
        for b in 0..11 {
            if c >> b & 1 == 1 {
                let at = i * 11 + b;
                payload[at / 8] |= 1 << (at % 8);
            }
        }
    }
    frame(RC_CHANNELS_PACKED, &payload)
}

/// A channel value for a pulse width in microseconds.
pub const fn from_us(us: u32) -> u16 {
    ((us as i32 - 1500) * 8 / 5 + 992) as u16
}

/// The type and payload of the frame at the start of `bytes`, if its
/// length and CRC are right.
pub fn parse(bytes: &[u8]) -> Option<(u8, &[u8])> {
    let len = usize::from(*bytes.get(1)?);
    let body = bytes.get(2..2 + len)?;
    let (data, crc) = body.split_at(len.checked_sub(1)?);
    (bytes[0] == SYNC && !data.is_empty() && crc8(data) == crc[0]).then(|| (data[0], &data[1..]))
}

/// The 16 channels of an RC channels payload.
pub fn channels(payload: &[u8]) -> Option<[u16; 16]> {
    (payload.len() == 22).then(|| {
        std::array::from_fn(|i| {
            (0..11).fold(0, |v, b| {
                let at = i * 11 + b;
                v | u16::from(payload[at / 8] >> (at % 8) & 1) << b
            })
        })
    })
}
