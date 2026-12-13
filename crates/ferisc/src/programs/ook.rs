//! 433 MHz on-off keyed remotes (garage doors, sockets, doorbells) with
//! the EV1527 code, the most common in learning-code transmitters: the
//! host builds the waveform for [`parallel::out`](super::parallel::out)
//! (one pin, a sample every `T`), whose pin keys a transmitter module
//! (FS1000A and the like); a receiver module's data pin, timed by
//! [`pulse::levels`](super::pulse::levels), is decoded by
//! [`decode_ev1527`].

/// The base period `T` of an EV1527 transmitter with its usual resistor,
/// in us (the code scales with it; receivers measure it from the sync).
pub const EV1527_T_US: u32 = 350;

/// Levels, one per `T`, of an EV1527 frame: the sync (1 T high, 31 T low)
/// then the 24 bits of `code` (20 address bits and 4 key bits), most
/// significant first, each 4 T: 1 T high then 3 T low for a 0, 3 T high
/// then 1 T low for a 1.
pub fn ev1527(code: u32) -> Vec<bool> {
    assert!(code < 1 << 24, "ook::ev1527: 24 bits");
    let mut levels = vec![true];
    levels.extend([false; 31]);
    for i in (0..24).rev() {
        let one = code >> i & 1 == 1;
        levels.extend([true, one, one, false]);
    }
    levels
}

/// Words for [`parallel::out`](super::parallel::out) with a width of 1:
/// `repeats` frames back to back (remotes send a code several times), then
/// the line low.
pub fn ev1527_words(code: u32, repeats: usize) -> Vec<u32> {
    let mut levels: Vec<u32> = (0..repeats).flat_map(|_| ev1527(code)).map(u32::from).collect();
    levels.push(1); // the sync that ends the last frame
    levels.extend([0; 31]);
    super::parallel::pack(1, &levels)
}

/// Decodes the EV1527 frames in a receiver's runs, as (level, us): every
/// code found after a sync, with `T` taken from the sync (1/32 of it).
pub fn decode_ev1527(runs: &[(bool, u32)]) -> Vec<u32> {
    let mut codes = Vec::new();
    let mut i = 0;
    while i + 1 < runs.len() {
        let (high, low) = (runs[i], runs[i + 1]);
        // A sync: a high run, then a low run 31 times as long.
        if high.0 && !low.0 && low.1 > 20 * high.1 && low.1 < 45 * high.1 {
            let t = (high.1 + low.1) / 32;
            let bits = &runs[i + 2..];
            let mut code = 0u32;
            let mut ok = bits.len() >= 48;
            for k in 0..24 {
                if !ok {
                    break;
                }
                let (h, l) = (bits[2 * k], bits[2 * k + 1]);
                let total = h.1 + l.1;
                ok = h.0 && !l.0 && total * 4 > 13 * t && total * 4 < 19 * t;
                code = code << 1 | u32::from(h.1 > 2 * t);
            }
            if ok {
                codes.push(code);
                i += 2 + 47; // the last bit's low run is not a sync
                continue;
            }
        }
        i += 1;
    }
    codes
}
