//! Absolute rotary encoders with a Gray-code output: `n` lines give the
//! shaft position as one of 2^n codes, and only one line changes from one
//! position to the next. The host turns positions into codes
//! ([`code`]) and [`parallel::out`](super::parallel::out) plays them on 4
//! or 8 lines, one position every `steps` steps, to emulate an encoder
//! (or a turning shaft) for a controller; no program of its own is needed.

/// The Gray code of `position`.
pub fn code(position: u32) -> u32 {
    position ^ position >> 1
}

/// The position of a Gray code.
pub fn position(mut code: u32) -> u32 {
    let mut p = 0;
    while code != 0 {
        p ^= code;
        code >>= 1;
    }
    p
}

/// Words for [`parallel::out`](super::parallel::out) with a width of
/// `width` (4 or 8): the codes of `positions` (modulo 2^width).
pub fn words(width: u8, positions: &[u32]) -> Vec<u32> {
    assert!(width == 4 || width == 8, "graycode::words: 4 or 8 lines");
    let mask = (1 << width) - 1;
    let codes: Vec<u32> = positions.iter().map(|&p| code(p & mask)).collect();
    super::parallel::pack(width, &codes)
}
