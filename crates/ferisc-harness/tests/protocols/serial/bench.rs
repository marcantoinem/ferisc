//! UART frames sent on one state machine and read back on another.

use crate::bench::*;

/// Sends `frames` (`bits` data bits, the parity bit included, LSB first)
/// from `uart::tx_frame` (SM0, GPIO 8) to `uart::rx_frame` (SM1), looped
/// back, 8 steps a bit at `step_hz`; returns the frames received (at the
/// bottom of each word), whether a framing error came up, and the line
/// (one sample a clock).
pub(crate) fn uart_wire(h: &mut Harness<'_>, frames: &[u32], bits: u8, stop_bits: u8, step_hz: u64) -> (Vec<u32>, bool, Vec<u16>) {
    use programs::uart;
    let (tx, rx) = (uart::tx_frame(8, bits, stop_bits), uart::rx_frame(8, bits, 4));
    h.load_into(0b01, &tx);
    h.load_into(0b10, &rx);
    let pins = Pins { out_base: 8, set_base: 8, in_base: 8, jmp_pin: 8, ..Pins::default() };
    h.configure_at(0, &tx, step_hz, pins);
    h.configure_at(1, &rx, step_hz, pins);
    h.exec(0, instr!(set(pins, 1)));
    h.loop_back();
    let before = h.replace_monitor(None);
    let line = h.capture(vec![Probe::output(0)]);
    h.enable(0b11);
    let mut got = Vec::new();
    h.feed(0, frames, |h| h.drain(1, &mut got));
    let frame_clocks = (60_000_000 / step_hz) as usize * 8 * (usize::from(bits) + 3);
    for _ in 0..10 {
        h.ticks(frame_clocks);
        h.drain(1, &mut got);
    }
    let error = h.read(Reg::IRQ) >> 4 & 1 == 1;
    h.enable(0);
    h.replace_monitor(before);
    let line = line.take();
    (got.into_iter().map(|w| w >> (32 - u32::from(bits))).collect(), error, line)
}

/// [`uart_wire`], with sigrok's `uart` decoder reading the line: 9-bit
/// frames as 8E1 (the parity checked), others as plain data bits.
pub(crate) fn uart_link(h: &mut Harness<'_>, frames: &[u32], bits: u8, stop_bits: u8, step_hz: u64) -> (Vec<u32>, bool) {
    let (got, error, line) = uart_wire(h, frames, bits, stop_bits, step_hz);
    let baud = step_hz / 8;
    let format = if bits == 9 { "data_bits=8:parity=even".to_string() } else { format!("data_bits={bits}") };
    let decoder = format!("uart:rx=0:baudrate={baud}:{format}:stop_bits={stop_bits}");
    let decoded = Sigrok::decode(&format!("uart_link_{baud}_{bits}"), &line, 60_000_000, &decoder, "uart=rx-data:rx-warnings");
    let mask = if bits == 9 { 0xFF } else { (1u32 << bits) - 1 };
    let expected: Vec<String> = frames.iter().map(|f| format!("{:02X}", f & mask)).collect();
    assert_eq!(decoded, expected, "sigrok's uart at {baud} baud");
    (got, error)
}

/// Bytes through an 8N1 link at `baud`.
pub(crate) fn uart_bytes(h: &mut Harness<'_>, bytes: &[u8], baud: u64) -> Vec<u8> {
    let frames: Vec<u32> = bytes.iter().map(|&b| u32::from(b)).collect();
    let (got, error) = uart_link(h, &frames, 8, 1, baud * 8);
    assert!(!error, "framing error");
    got.into_iter().map(|w| w as u8).collect()
}
