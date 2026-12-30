//! Devices on the board that talk to the chip: each turns a message into
//! waves for one or more pads, runs of (level, cycles) played over the
//! pads' own mode. They only send: what the chip answers shows on its pins
//! and in the decoders.

use serde_json::{Value, json};

use crate::chip::Chip;
use crate::decode::LINE_CODES;
use crate::words;

/// The catalog for the page. Kinds: "pin" (a GPIO the chip reads, 0 to
/// 12), "num", "text" (words: 0x41, 66, 'hi'), or a list of choices.
pub fn catalog() -> Value {
    let mut all = senders();
    all.as_array_mut().expect("a list").extend(crate::models::catalog());
    all
}

fn senders() -> Value {
    let pin = |key: &str, label: &str, value: u32| json!({"key": key, "label": label, "kind": "pin", "value": value});
    let num = |key: &str, label: &str, value: u32| json!({"key": key, "label": label, "kind": "num", "value": value});
    let text = |key: &str, label: &str, value: &str| json!({"key": key, "label": label, "kind": "text", "value": value});
    json!([
        {"type": "uart", "name": "UART sender", "params": [
            pin("pin", "pin", 8), num("bit", "cycles per bit", 16),
            {"key": "parity", "label": "parity", "kind": ["none", "even", "odd"], "value": "none"},
            text("data", "bytes", "'hello'")]},
        {"type": "ps2", "name": "PS/2 keyboard", "params": [
            pin("data", "DATA pin", 8), pin("clock", "CLK pin", 9),
            num("half", "half clock (cycles)", 2400), text("bytes", "scan codes", "0x1c, 0xf0, 0x1c")]},
        {"type": "nec", "name": "NEC IR remote", "params": [
            pin("pin", "receiver output", 8), num("address", "address", 4), num("command", "command", 8),
            num("repeats", "repeat codes", 0), num("unit", "cycles per 562.5 µs unit", 33750)]},
        {"type": "levels", "name": "Levels", "params": [
            pin("pin", "pin", 8), text("runs", "level cycles, ...", "0 100, 1 50, 0 200")]},
        // Any protocol that has no device of its own: words as bits in a line code.
        {"type": "line", "name": "Bits", "params": [
            pin("pin", "pin", 8), num("bit", "cycles per bit", 16),
            {"key": "code", "label": "code", "kind": LINE_CODES, "value": "nrz"},
            num("bits", "bits per word", 8),
            {"key": "order", "label": "order", "kind": ["lsb first", "msb first"], "value": "lsb first"},
            {"key": "idle", "label": "idle", "kind": ["low", "high"], "value": "low"},
            text("data", "words", "0x55 0xd5 'hi'")]},
    ])
}

type Runs = Vec<(u32, u32)>;

/// Runs with neighbours of the same level merged.
fn merge(runs: Runs) -> Runs {
    let mut out: Runs = Vec::new();
    for (v, n) in runs {
        if n == 0 {
            continue;
        }
        match out.last_mut() {
            Some(last) if last.0 == v => last.1 += n,
            _ => out.push((v, n)),
        }
    }
    out
}

fn num(p: &Value, key: &str) -> u32 {
    match &p[key] {
        Value::Number(n) => n.as_u64().unwrap_or(0) as u32,
        Value::String(s) => words::number(s).unwrap_or(0),
        _ => 0,
    }
}

fn text(p: &Value, key: &str) -> String {
    p[key].as_str().map_or_else(|| p[key].to_string(), str::to_string)
}

fn bytes(p: &Value, key: &str) -> Vec<u32> {
    words::parse(&text(p, key)).into_iter().map(|w| w & 0xFF).collect()
}

/// The waves of a device setup: (gpio, runs).
pub fn waves(p: &Value) -> Vec<(u32, Runs)> {
    match p["type"].as_str().unwrap_or("") {
        "uart" => {
            let bit = num(p, "bit").max(1);
            let parity = text(p, "parity");
            let mut runs = vec![(1, 2 * bit)];
            for b in bytes(p, "data") {
                runs.push((0, bit));
                for i in 0..8 {
                    runs.push((b >> i & 1, bit));
                }
                if parity != "none" {
                    runs.push((b.count_ones() & 1 ^ u32::from(parity == "odd"), bit));
                }
                runs.push((1, 2 * bit)); // stop bit and a bit of idle
            }
            vec![(num(p, "pin"), merge(runs))]
        }
        "ps2" => {
            // 11 bits per frame; DATA changes while CLK is high, in the
            // middle of its high half, and the host reads it when CLK falls.
            let half = num(p, "half").max(2);
            let (mut data, mut clock) = (vec![(1, 4 * half)], vec![(1, 4 * half)]);
            for b in bytes(p, "bytes") {
                let mut bits = vec![0];
                bits.extend((0..8).map(|i| b >> i & 1));
                bits.extend([1 - (b.count_ones() & 1), 1]);
                for bit in bits {
                    data.push((bit, 2 * half));
                    clock.extend([(1, half >> 1), (0, half), (1, half - (half >> 1))]);
                }
                data.push((1, 20 * half));
                clock.push((1, 20 * half));
            }
            vec![(num(p, "data"), merge(data)), (num(p, "clock"), merge(clock))]
        }
        "nec" => {
            // A demodulating receiver's output: low during a burst.
            let unit = num(p, "unit").max(1);
            let (a, c) = (num(p, "address") & 0xFF, num(p, "command") & 0xFF);
            let word = a | (!a & 0xFF) << 8 | c << 16 | (!c & 0xFF) << 24;
            let mut runs = vec![(1, unit), (0, 16 * unit), (1, 8 * unit)];
            for i in 0..32 {
                runs.extend([(0, unit), (1, if word >> i & 1 == 1 { 3 * unit } else { unit })]);
            }
            runs.extend([(0, unit), (1, 72 * unit)]);
            for _ in 0..num(p, "repeats") {
                runs.extend([(0, 16 * unit), (1, 4 * unit), (0, unit), (1, 171 * unit)]);
            }
            vec![(num(p, "pin"), merge(runs))]
        }
        "levels" => {
            let n = words::parse(&text(p, "runs"));
            let runs = n.chunks_exact(2).map(|w| (w[0] & 1, w[1])).collect();
            vec![(num(p, "pin"), merge(runs))]
        }
        "line" => {
            // See decode::LINE_CODES. The line is idle two bit times around the words.
            let bit = num(p, "bit").max(2);
            let width = num(p, "bits").clamp(1, 32);
            let msb = text(p, "order").starts_with("msb");
            let idle = u32::from(text(p, "idle") == "high");
            let code = text(p, "code");
            let mut level = idle;
            let mut runs = vec![(idle, 2 * bit)];
            for w in words::parse(&text(p, "data")) {
                for i in 0..width {
                    let b = w >> if msb { width - 1 - i } else { i } & 1;
                    if code.starts_with("manchester") {
                        let second = b ^ u32::from(code.ends_with("inverted"));
                        runs.extend([(1 - second, bit / 2), (second, bit - bit / 2)]);
                        continue;
                    }
                    level = if code == "nrzi" { level ^ (1 - b) } else { b };
                    runs.push((level, bit));
                }
            }
            runs.push((idle, 2 * bit));
            vec![(num(p, "pin"), merge(runs))]
        }
        _ => Vec::new(),
    }
}

/// Plays a device setup `delay` cycles from now; returns the cycles until
/// its longest wave ends.
pub fn play(chip: &mut impl Chip, p: &Value, delay: u32) -> u32 {
    let mut longest = 0;
    for (gpio, runs) in waves(p) {
        longest = longest.max(runs.iter().map(|r| r.1).sum::<u32>());
        let encoded: Vec<u32> = runs.iter().map(|&(v, n)| n << 1 | v & 1).collect();
        chip.pad_wave(gpio, &encoded, delay);
    }
    longest + delay
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uart_sender() {
        let w = waves(&json!({"type": "uart", "pin": 8, "bit": 10, "parity": "none", "data": "'A'"}));
        // idle, start, 1 0 0 0 0 0 1 0 (LSB first), stop
        assert_eq!(w, [(8, vec![(1, 20), (0, 10), (1, 10), (0, 50), (1, 10), (0, 10), (1, 20)])]);
        let even = waves(&json!({"type": "uart", "pin": 8, "bit": 1, "parity": "even", "data": "3"}));
        assert_eq!(even[0].1, [(1, 2), (0, 1), (1, 2), (0, 7), (1, 2)]); // 0x03: six zeros and an even parity of 0
    }

    #[test]
    fn ps2_frame_lengths() {
        let w = waves(&json!({"type": "ps2", "data": 8, "clock": 9, "half": 100, "bytes": "0x1c"}));
        let total = |r: &Runs| r.iter().map(|x| x.1).sum::<u32>();
        assert_eq!(total(&w[0].1), total(&w[1].1));
        assert_eq!(w[1].1.iter().filter(|r| r.0 == 0).count(), 11);
    }

    #[test]
    fn nec_and_levels() {
        let w = waves(&json!({"type": "nec", "pin": 8, "address": 4, "command": 8, "repeats": 1, "unit": 1}));
        let total: u32 = w[0].1.iter().map(|r| r.1).sum();
        assert_eq!(total, 25 + 32 + 16 + 16 * 3 + 73 + 192);
        let l = waves(&json!({"type": "levels", "pin": 3, "runs": "0 100, 0 50, 1 20"}));
        assert_eq!(l, [(3, vec![(0, 150), (1, 20)])]);
    }
}
