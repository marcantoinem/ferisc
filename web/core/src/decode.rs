//! Protocol decoders for the waveforms, like a logic analyser's: each turns
//! the levels of a few trace rows into frames. Times are cycles of the
//! 60 MHz clock.
//!
//! Row ids (as app/lib/signals.js): 0..14 GPIO driven by the chip, 100 + n
//! the inputs 8..12, 200..203 host SCK, CS, MOSI, MISO, 300 + n IRQ flags.

use serde::Serialize;
use serde_json::{Value, json};

use crate::chip::Chip;

/// Bit of a one-bit row in a trace cycle's first word (see web/sim/sim.cpp).
pub fn row_bit(row: i64) -> Option<u32> {
    match row {
        0..=14 => Some(row as u32),
        108..=112 => Some(row as u32 - 100 + 7),
        200..=203 => Some(row as u32 - 200 + 20),
        300..=307 => Some(row as u32 - 300 + 24),
        _ => None,
    }
}

/// Levels of the rows of a trace.
pub trait Levels {
    fn level(&self, row: i64, cycle: u64) -> u32;
}

/// A copy of the chip's trace over [begin, end), clipped to what the ring
/// still holds; cycles outside read 0.
pub struct Snapshot {
    begin: u64,
    pins: Vec<u32>,
}

impl Snapshot {
    pub fn new(chip: &impl Chip, begin: u64, end: u64) -> Snapshot {
        let written = chip.trace_written();
        let first = written.saturating_sub(u64::from(chip.trace_capacity()));
        let (begin, end) = (begin.max(first), end.min(written));
        Snapshot { begin, pins: if begin < end { chip.trace_pins(begin, end) } else { Vec::new() } }
    }
}

impl Levels for Snapshot {
    fn level(&self, row: i64, cycle: u64) -> u32 {
        let word = cycle.checked_sub(self.begin).and_then(|i| self.pins.get(i as usize)).copied().unwrap_or(0);
        row_bit(row).map_or(0, |shift| word >> shift & 1)
    }
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Frame {
    pub start: u64,
    pub end: u64,
    pub text: String,
    /// "data", "ctrl" (start, stop, reset...), "ack", "nack" or "err".
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

fn frame(start: u64, end: u64, text: String, kind: &'static str, value: Option<u32>) -> Frame {
    Frame { start, end, text, kind, value, color: None }
}

fn printable(v: u32) -> String {
    if (32..127).contains(&v) { format!(" '{}'", char::from(v as u8)) } else { String::new() }
}

fn byte_text(v: u32) -> String {
    format!("{v:02x}{}", printable(v))
}

/// The line codes of the generic decoder and sender: each bit lasts one bit
/// time. `nrz`: the level is the bit. `nrzi`: a 0 toggles the line at the
/// start of its bit (as USB). `manchester`: an edge in the middle of each
/// bit, rising for a 1 (IEEE 802.3); `manchester inverted`: falling for a 1.
pub const LINE_CODES: [&str; 4] = ["nrz", "nrzi", "manchester", "manchester inverted"];

/// The catalog for the page: each decoder's parameters. Kinds: "row" (a
/// one-bit trace row, -1 for none when optional), "num", or a list of
/// choices.
pub fn catalog() -> Value {
    let row = |key: &str, label: &str| json!({"key": key, "label": label, "kind": "row"});
    let opt_row = |key: &str, label: &str| json!({"key": key, "label": label, "kind": "row", "optional": true, "value": -1});
    let num = |key: &str, label: &str, value: u32| json!({"key": key, "label": label, "kind": "num", "value": value});
    let choice = |key: &str, label: &str, choices: &[&str], value: &str| json!({"key": key, "label": label, "kind": choices, "value": value});
    json!([
        {"type": "uart", "name": "UART", "params": [
            row("rx", "line"), num("bit", "cycles per bit", 16), num("bits", "data bits", 8),
            choice("parity", "parity", &["none", "even", "odd"], "none"),
            choice("invert", "idle", &["high", "low"], "high")]},
        {"type": "spi", "name": "SPI", "params": [
            row("sck", "SCK"), row("mosi", "MOSI"), opt_row("miso", "MISO"), opt_row("cs", "CS (low)"),
            choice("mode", "mode", &["0", "1", "2", "3"], "0"), num("bits", "bits", 8)]},
        {"type": "i2c", "name": "I2C", "params": [row("scl", "SCL"), row("sda", "SDA")]},
        {"type": "onewire", "name": "1-Wire", "params": [
            row("line", "bus"), num("slot", "0/1 limit (cycles)", 900), num("reset", "reset limit (cycles)", 24000)]},
        {"type": "ws2812", "name": "WS2812", "params": [
            row("line", "data"), num("one", "1 if high over (cycles)", 36), num("reset", "reset if low over (cycles)", 600)]},
        {"type": "ps2", "name": "PS/2", "params": [row("clock", "clock"), row("data", "data")]},
        // Any protocol that has no decoder of its own: its bits, as words.
        {"type": "line", "name": "Bits", "params": [
            row("line", "line"), num("bit", "cycles per bit", 16), choice("code", "code", &LINE_CODES, "nrz"),
            num("bits", "bits per word", 8), choice("order", "order", &["lsb first", "msb first"], "lsb first"),
            choice("idle", "idle", &["low", "high"], "low")]},
    ])
}

/// A setup's parameter: a number, or a choice as text.
struct Params<'a>(&'a Value);

impl Params<'_> {
    fn num(&self, key: &str) -> i64 {
        match &self.0[key] {
            Value::Number(n) => n.as_i64().unwrap_or(0),
            Value::String(s) => s.parse().unwrap_or(0),
            _ => 0,
        }
    }
    fn text(&self, key: &str) -> String {
        match &self.0[key] {
            Value::String(s) => s.clone(),
            v => v.to_string(),
        }
    }
}

/// Runs decoder setup `setup` ({type, params...}) over cycles [begin, end).
pub fn decode(levels: &impl Levels, setup: &Value, begin: u64, end: u64) -> Vec<Frame> {
    if end < begin + 2 {
        return Vec::new();
    }
    let p = Params(setup);
    let at = |row: i64, c: u64| levels.level(row, c);
    match setup["type"].as_str().unwrap_or("") {
        "uart" => uart(&at, &p, begin, end),
        "spi" => spi(&at, &p, begin, end),
        "i2c" => i2c(&at, &p, begin, end),
        "onewire" => onewire(&at, &p, begin, end),
        "ws2812" => ws2812(&at, &p, begin, end),
        "ps2" => ps2(&at, &p, begin, end),
        "line" => line(&at, &p, begin, end),
        _ => Vec::new(),
    }
}

/// Pulses at `polarity` on `row`: (start, end) pairs.
fn pulses(at: &impl Fn(i64, u64) -> u32, row: i64, begin: u64, end: u64, polarity: u32) -> Vec<(u64, u64)> {
    let mut out = Vec::new();
    let mut prev = at(row, begin);
    let mut start = None;
    for c in begin + 1..end {
        let v = at(row, c);
        if v != prev {
            if v == polarity {
                start = Some(c);
            } else if let Some(s) = start.take() {
                out.push((s, c));
            }
        }
        prev = v;
    }
    out
}

fn uart(at: &impl Fn(i64, u64) -> u32, p: &Params, begin: u64, end: u64) -> Vec<Frame> {
    let rx = p.num("rx");
    let inv = u32::from(p.text("invert") == "low");
    let level = |c: f64| at(rx, c as u64) ^ inv;
    let bit = p.num("bit").max(2) as f64;
    let bits = p.num("bits").clamp(1, 32) as u32;
    let parity = p.text("parity");
    let extra = if parity == "none" { 0.0 } else { 1.0 };
    let mut out = Vec::new();
    let mut c = begin + 1;
    while c < end {
        let cf = c as f64;
        if !(level(cf - 1.0) == 1 && level(cf) == 0) {
            c += 1;
            continue;
        }
        let stop_at = cf + bit * (1.0 + f64::from(bits) + extra + 0.5);
        if stop_at >= end as f64 {
            break;
        }
        if level(cf + bit / 2.0) != 0 {
            c += 1;
            continue;
        }
        let (mut v, mut ones) = (0u32, 0u32);
        for i in 0..bits {
            let b = level(cf + bit * (1.5 + f64::from(i)));
            v |= b << i;
            ones += b;
        }
        let mut text = byte_text(v);
        let mut kind = "data";
        if extra > 0.0 {
            ones += level(cf + bit * (1.5 + f64::from(bits)));
            if ones & 1 != u32::from(parity == "odd") {
                text += " parity!";
                kind = "err";
            }
        }
        if level(stop_at) != 1 {
            text += " no stop";
            kind = "err";
        }
        let fend = (cf + bit * (1.0 + f64::from(bits) + extra + 1.0)) as u64;
        out.push(frame(c, fend, text, kind, Some(v)));
        c = stop_at as u64 + 1;
    }
    out
}

fn spi(at: &impl Fn(i64, u64) -> u32, p: &Params, begin: u64, end: u64) -> Vec<Frame> {
    let mode = p.num("mode");
    let sample_rise = (mode >> 1 ^ mode & 1) == 0;
    let bits = p.num("bits").clamp(1, 32) as u32;
    let (sck, mosi_row, miso_row, cs_row) = (p.num("sck"), p.num("mosi"), p.num("miso"), p.num("cs"));
    let mut out = Vec::new();
    let (mut n, mut mosi, mut miso, mut first) = (0, 0u32, 0u32, 0);
    let mut prev_sck = at(sck, begin);
    let mut prev_cs = if cs_row >= 0 { at(cs_row, begin) } else { 0 };
    let width = bits.div_ceil(4) as usize;
    for c in begin + 1..end {
        if cs_row >= 0 {
            let cs = at(cs_row, c);
            if cs != prev_cs {
                n = 0; // a frame starts and ends with CS
            }
            prev_cs = cs;
            if cs == 1 {
                prev_sck = at(sck, c);
                continue;
            }
        }
        let s = at(sck, c);
        if s != prev_sck && s == u32::from(sample_rise) {
            if n == 0 {
                first = c;
                mosi = 0;
                miso = 0;
            }
            mosi = mosi << 1 | at(mosi_row, c);
            if miso_row >= 0 {
                miso = miso << 1 | at(miso_row, c);
            }
            n += 1;
            if n == bits {
                let text = if miso_row >= 0 {
                    format!("{mosi:0width$x} / {miso:0width$x}")
                } else {
                    format!("{mosi:0width$x}")
                };
                out.push(frame(first, c + 1, text, "data", Some(mosi)));
                n = 0;
            }
        }
        prev_sck = s;
    }
    out
}

fn i2c(at: &impl Fn(i64, u64) -> u32, p: &Params, begin: u64, end: u64) -> Vec<Frame> {
    let (scl_row, sda_row) = (p.num("scl"), p.num("sda"));
    let mut out = Vec::new();
    let (mut scl, mut sda) = (at(scl_row, begin), at(sda_row, begin));
    let (mut n, mut v, mut first, mut address) = (-1i32, 0u32, 0, false);
    for c in begin + 1..end {
        let (ncl, nda) = (at(scl_row, c), at(sda_row, c));
        if scl == 1 && ncl == 1 && nda != sda {
            // SDA moves while SCL is high: START (falls) or STOP (rises).
            let text = if nda == 1 { "P" } else { "S" };
            out.push(frame(c, c + 1, text.into(), "ctrl", None));
            n = if nda == 1 { -1 } else { 0 };
            v = 0;
            address = nda == 0;
        } else if scl == 0 && ncl == 1 && n >= 0 {
            if n == 0 {
                first = c;
            }
            if n < 8 {
                v = v << 1 | nda;
                n += 1;
            } else {
                let ack = nda == 0;
                let text = if address {
                    format!("{} {:02x}", if v & 1 == 1 { "R" } else { "W" }, v >> 1)
                } else {
                    byte_text(v)
                };
                let text = format!("{text} {}", if ack { "A" } else { "N" });
                out.push(frame(first, c + 1, text, if ack { "ack" } else { "nack" }, Some(v)));
                address = false;
                n = 0;
                v = 0;
            }
        }
        scl = ncl;
        sda = nda;
    }
    out
}

fn onewire(at: &impl Fn(i64, u64) -> u32, p: &Params, begin: u64, end: u64) -> Vec<Frame> {
    let (slot, reset) = (p.num("slot") as u64, p.num("reset") as u64);
    let mut out = Vec::new();
    let (mut n, mut v, mut first, mut after_reset) = (0, 0u32, 0, false);
    for (fall, rise) in pulses(at, p.num("line"), begin, end, 0) {
        let w = rise - fall;
        if w >= reset {
            out.push(frame(fall, rise, "reset".into(), "ctrl", None));
            n = 0;
            v = 0;
            after_reset = true;
            continue;
        }
        if after_reset {
            // The first low pulse after a reset is the devices' presence.
            out.push(frame(fall, rise, "presence".into(), "ack", None));
            after_reset = false;
            continue;
        }
        if n == 0 {
            first = fall;
        }
        v |= u32::from(w < slot) << n;
        n += 1;
        if n == 8 {
            out.push(frame(first, rise, byte_text(v), "data", Some(v)));
            n = 0;
            v = 0;
        }
    }
    out
}

fn ws2812(at: &impl Fn(i64, u64) -> u32, p: &Params, begin: u64, end: u64) -> Vec<Frame> {
    let (one, reset) = (p.num("one") as u64, p.num("reset") as u64);
    let mut out = Vec::new();
    let (mut n, mut v, mut first) = (0, 0u32, 0);
    let mut last_fall: Option<u64> = None;
    for (rise, fall) in pulses(at, p.num("line"), begin, end, 1) {
        if last_fall.is_none_or(|l| rise - l > reset) {
            n = 0;
            v = 0;
        }
        last_fall = Some(fall);
        if n == 0 {
            first = rise;
        }
        v = v << 1 | u32::from(fall - rise > one);
        n += 1;
        if n == 24 {
            let (g, r, b) = (v >> 16, v >> 8 & 0xFF, v & 0xFF);
            let mut f = frame(first, fall, format!("#{r:02x}{g:02x}{b:02x}"), "data", Some(v));
            f.color = Some(format!("rgb({r},{g},{b})"));
            out.push(f);
            n = 0;
            v = 0;
        }
    }
    out
}

fn ps2(at: &impl Fn(i64, u64) -> u32, p: &Params, begin: u64, end: u64) -> Vec<Frame> {
    // Device to host: 11 bits read on the clock's falling edges: start 0,
    // 8 data bits LSB first, odd parity, stop 1.
    let (clock, data) = (p.num("clock"), p.num("data"));
    let mut out = Vec::new();
    let (mut n, mut v, mut ones, mut first) = (0, 0u32, 0u32, 0);
    let mut last_fall: Option<u64> = None;
    let mut prev = at(clock, begin);
    for c in begin + 1..end {
        let now = at(clock, c);
        let fell = prev == 1 && now == 0;
        prev = now;
        if !fell {
            continue;
        }
        if last_fall.is_some_and(|l| c - l > 6000) {
            n = 0; // more than 100 µs: a new frame
        }
        last_fall = Some(c);
        let d = at(data, c);
        match n {
            0 => {
                if d != 0 {
                    continue;
                }
                first = c;
                v = 0;
                ones = 0;
            }
            1..=8 => {
                v |= d << (n - 1);
                ones += d;
            }
            9 => ones += d,
            _ => {
                let ok = ones & 1 == 1 && d == 1;
                let text = format!("{v:02x}{}", if ok { "" } else { " bad" });
                out.push(frame(first, c + 1, text, if ok { "data" } else { "err" }, Some(v)));
                n = 0;
                continue;
            }
        }
        n += 1;
    }
    out
}

/// One decoded bit: where it starts and ends, and its value.
type Bit = (u64, u64, u32);

/// The bits of a line in a generic code (see [`LINE_CODES`]), as words of
/// `bits` bits. A frame starts at the first edge after the line was idle,
/// and each edge sets the bit clock again, so a bit time a little off does
/// not add up. Manchester ends a frame where the edge of a bit is missing;
/// `nrz` and `nrzi` have no such mark, and end it with a whole word of
/// idle line (`nrzi`: of bits that do not toggle), which is dropped.
fn line(at: &impl Fn(i64, u64) -> u32, p: &Params, begin: u64, end: u64) -> Vec<Frame> {
    let row = p.num("line");
    let t = p.num("bit").max(2) as f64;
    let width = p.num("bits").clamp(1, 32) as usize;
    let msb = p.text("order").starts_with("msb");
    let idle = u32::from(p.text("idle") == "high");
    let code = p.text("code");
    let mut edges = Vec::new(); // (cycle, level after it)
    let mut prev = at(row, begin);
    for c in begin + 1..end {
        let v = at(row, c);
        if v != prev {
            edges.push((c, v));
            prev = v;
        }
    }
    let frames: Vec<Vec<Bit>> = if code.starts_with("manchester") {
        manchester(&edges, t, u32::from(code.ends_with("inverted")))
    } else {
        clocked(&edges, at(row, begin), t, width, code == "nrzi", idle, end)
    };
    let digits = width.div_ceil(4);
    let mut out = Vec::new();
    for bits in frames {
        for word in bits.chunks(width) {
            let (start, stop) = (word[0].0, word[word.len() - 1].1);
            if word.len() < width {
                out.push(frame(start, stop, format!("+{} bit{}", word.len(), if word.len() == 1 { "" } else { "s" }), "ctrl", None));
                continue;
            }
            let v = word.iter().enumerate().fold(0u32, |v, (i, b)| v | b.2 << if msb { width - 1 - i } else { i });
            let text = format!("{v:0digits$x}{}", if width == 8 { printable(v) } else { String::new() });
            out.push(frame(start, stop, text, "data", Some(v)));
        }
    }
    out
}

/// Manchester: bursts of edges at most a bit time apart. The first two
/// edges a whole bit apart are both in the middle of a bit, which tells
/// which of the edges before them are.
fn manchester(edges: &[(u64, u32)], t: f64, inverted: u32) -> Vec<Vec<Bit>> {
    let gap = |a: usize, b: usize| (edges[b].0 - edges[a].0) as f64;
    let mut out = Vec::new();
    let mut first = 0;
    while first < edges.len() {
        let mut last = first;
        while last + 1 < edges.len() && gap(last, last + 1) < 1.5 * t {
            last += 1;
        }
        // Half bits until the first whole one: an odd count means the
        // burst starts on the edge between two bits.
        let halves = (first..last).take_while(|&i| gap(i, i + 1) < 0.75 * t).count();
        let mut k = first + if halves < last - first { halves & 1 } else { 0 };
        let mut bits = Vec::new();
        while last > first && k <= last {
            let mid = edges[k].0 as f64;
            bits.push(((mid - t / 2.0).max(0.0) as u64, (mid + t / 2.0) as u64, edges[k].1 ^ inverted));
            k = match () {
                () if k < last && gap(k, k + 1) > 0.75 * t => k + 1,
                () if k + 1 < last && gap(k, k + 2) < 1.25 * t => k + 2,
                () => break,
            };
        }
        if !bits.is_empty() {
            out.push(bits);
        }
        first = last + 1;
    }
    out
}

/// `nrz` and `nrzi`: a bit every `t` cycles from the first edge off the
/// idle line, the clock set again by each edge.
fn clocked(edges: &[(u64, u32)], before: u32, t: f64, width: usize, nrzi: bool, idle: u32, end: u64) -> Vec<Vec<Bit>> {
    let at = |i: usize| edges[i].0 as f64;
    let quiet = if nrzi { 1 } else { idle };
    let mut out = Vec::new();
    let mut k = 0; // the edge that starts the frame
    while k < edges.len() {
        let mut bits: Vec<Bit> = Vec::new();
        let mut start = at(k);
        let mut j = k; // the first edge that is not before this bit
        loop {
            while j < edges.len() && at(j) < start - t / 2.0 {
                j += 1;
            }
            let toggled = j < edges.len() && at(j) < start + t / 2.0;
            let mut m = j; // the first edge past the middle of this bit
            while m < edges.len() && at(m) <= start + t / 2.0 {
                m += 1;
            }
            let level = if m == 0 { before } else { edges[m - 1].1 };
            // The edge that ends this bit, when there is one, sets the clock.
            let next = if m < edges.len() && at(m) < start + 1.5 * t { at(m) } else { start + t };
            if next > end as f64 {
                break;
            }
            bits.push((start as u64, next as u64, if nrzi { u32::from(!toggled) } else { level }));
            (start, j) = (next, m);
            if bits.len().is_multiple_of(width) && bits[bits.len() - width..].iter().all(|b| b.2 == quiet) {
                bits.truncate(bits.len() - width);
                break;
            }
        }
        if !bits.is_empty() {
            out.push(bits);
        }
        while j < edges.len() && at(j) < start {
            j += 1;
        }
        k = j.max(k + 1);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// Rows as runs of (level, cycles).
    struct Lines(HashMap<i64, Vec<u32>>);

    impl Lines {
        fn new(rows: &[(i64, &[(u32, u64)])]) -> Lines {
            Lines(rows.iter().map(|(r, runs)| (*r, runs.iter().flat_map(|&(v, n)| std::iter::repeat_n(v, n as usize)).collect())).collect())
        }
        fn len(&self) -> u64 {
            self.0.values().map(|v| v.len() as u64).max().unwrap_or(0)
        }
    }

    impl Levels for Lines {
        fn level(&self, row: i64, c: u64) -> u32 {
            let v = &self.0[&row];
            v.get(c as usize).copied().unwrap_or(*v.last().unwrap())
        }
    }

    fn uart_runs(bytes: &[u8], bit: u64, parity: Option<bool>) -> Vec<(u32, u64)> {
        let mut runs = vec![(1, 2 * bit)];
        for &b in bytes {
            runs.push((0, bit));
            for i in 0..8 {
                runs.push((u32::from(b >> i & 1), bit));
            }
            if let Some(odd) = parity {
                runs.push(((b.count_ones() & 1) ^ u32::from(odd), bit));
            }
            runs.push((1, 2 * bit));
        }
        runs
    }

    fn texts(f: &[Frame]) -> Vec<&str> {
        f.iter().map(|f| f.text.as_str()).collect()
    }

    #[test]
    fn uart_bytes_parity_and_framing() {
        let l = Lines::new(&[(8, &uart_runs(b"Hi", 16, None))]);
        let f = decode(&l, &json!({"type": "uart", "rx": 8, "bit": 16, "bits": 8, "parity": "none", "invert": "high"}), 0, l.len());
        assert_eq!(texts(&f), ["48 'H'", "69 'i'"]);
        let l = Lines::new(&[(8, &uart_runs(b"H", 16, Some(false)))]);
        let even = decode(&l, &json!({"type": "uart", "rx": 8, "bit": 16, "bits": 8, "parity": "even"}), 0, l.len());
        assert_eq!(even[0].kind, "data");
        let odd = decode(&l, &json!({"type": "uart", "rx": 8, "bit": 16, "bits": 8, "parity": "odd"}), 0, l.len());
        assert_eq!(odd[0].text, "48 'H' parity!");
    }

    #[test]
    fn spi_mode_0_with_cs() {
        // CS low, 8 bits of 0xA5 on MOSI, sampled on SCK rises.
        let mut sck = vec![(0, 4)];
        let mut mosi = vec![(0, 4)];
        for i in (0..8).rev() {
            sck.extend([(0, 2), (1, 2)]);
            mosi.push((0xA5 >> i & 1, 4));
        }
        sck.push((0, 4));
        mosi.push((0, 4));
        let cs: Vec<(u32, u64)> = vec![(1, 2), (0, 34), (1, 4)];
        let l = Lines::new(&[(8, &sck), (9, &mosi), (10, &cs)]);
        let f = decode(&l, &json!({"type": "spi", "sck": 8, "mosi": 9, "miso": -1, "cs": 10, "mode": "0", "bits": 8}), 0, l.len());
        assert_eq!(texts(&f), ["a5"]);
    }

    #[test]
    fn i2c_start_address_data_stop() {
        // SCL row 1, SDA row 0; each bit: SDA set while SCL low, then SCL high.
        let (mut scl, mut sda) = (vec![(1, 4)], vec![(1, 2), (0, 2)]); // START
        let mut bit = |b: u32| {
            scl.extend([(0, 2), (1, 2)]);
            sda.push((b, 4));
        };
        for i in (0..8).rev() {
            bit(0x84 >> i & 1); // address 0x42, write
        }
        bit(0); // ACK
        for i in (0..8).rev() {
            bit(0x41 >> i & 1);
        }
        bit(1); // NACK
        scl.extend([(0, 2), (1, 6)]);
        sda.extend([(0, 4), (1, 4)]); // STOP
        let l = Lines::new(&[(1, &scl), (0, &sda)]);
        let f = decode(&l, &json!({"type": "i2c", "scl": 1, "sda": 0}), 0, l.len());
        assert_eq!(texts(&f), ["S", "W 42 A", "41 'A' N", "P"]);
    }

    #[test]
    fn onewire_reset_presence_byte() {
        let mut runs = vec![(1, 10), (0, 30000), (1, 100), (0, 5000), (1, 3000)];
        for i in 0..8 {
            runs.push((0, if 0xA5 >> i & 1 == 1 { 300 } else { 3600 }));
            runs.push((1, 600));
        }
        let l = Lines::new(&[(0, &runs)]);
        let f = decode(&l, &json!({"type": "onewire", "line": 0, "slot": 900, "reset": 24000}), 0, l.len());
        assert_eq!(texts(&f), ["reset", "presence", "a5"]);
    }

    #[test]
    fn ws2812_colours() {
        let mut runs = vec![(0, 1000)];
        let grb: u32 = 0x10_20_30;
        for i in (0..24).rev() {
            if grb >> i & 1 == 1 { runs.extend([(1, 48), (0, 27)]) } else { runs.extend([(1, 24), (0, 51)]) }
        }
        runs.push((0, 1000));
        let l = Lines::new(&[(8, &runs)]);
        let f = decode(&l, &json!({"type": "ws2812", "line": 8, "one": 36, "reset": 600}), 0, l.len());
        assert_eq!(texts(&f), ["#201030"]);
        assert_eq!(f[0].color.as_deref(), Some("rgb(32,16,48)"));
    }

    #[test]
    fn ps2_scan_code() {
        let (mut clock, mut data) = (vec![(1, 100)], vec![(1, 100)]);
        let b = 0x1Cu32;
        let mut bits = vec![0];
        bits.extend((0..8).map(|i| b >> i & 1));
        bits.extend([1 - (b.count_ones() & 1), 1]);
        for bit in bits {
            data.push((bit, 40));
            clock.extend([(1, 10), (0, 20), (1, 10)]);
        }
        clock.push((1, 100));
        data.push((1, 100));
        let l = Lines::new(&[(108, &data), (109, &clock)]);
        let f = decode(&l, &json!({"type": "ps2", "data": 108, "clock": 109}), 0, l.len());
        assert_eq!(texts(&f), ["1c"]);
    }

    #[test]
    fn line_codes_read_what_the_sender_sends() {
        // nrz starts on a bit off the idle level and nrzi on a 0; a word of
        // idle line ends their frame.
        let data = [("nrz", "0x81 0x55 0xd5 'hi' 0xff 0x80 1"), ("nrzi", "0x7e 0x55 0xd5 'hi' 0 0x80 1")];
        let any = "0x55 0x55 0xd5 'hi' 0 0xff 0x80 1";
        for code in LINE_CODES {
            for order in ["lsb first", "msb first"] {
                for bit in [6, 7, 16] {
                    let words = data.iter().find(|d| d.0 == code).map_or(any, |d| d.1);
                    let setup = json!({"type": "line", "line": 5, "bit": bit, "code": code, "bits": 8, "order": order, "idle": "low", "data": words});
                    let runs: Vec<(u32, u64)> = crate::devices::waves(&setup)[0].1.iter().map(|&(v, n)| (v, u64::from(n))).collect();
                    let l = Lines::new(&[(5, &runs)]);
                    let f = decode(&l, &setup, 0, l.len() + 400);
                    let got: Vec<u32> = f.iter().filter_map(|f| f.value).collect();
                    assert_eq!(got, crate::words::parse(words), "{code}, {order}, {bit} cycles per bit: {:?}", texts(&f));
                }
            }
        }
    }

    #[test]
    fn line_code_words_bit_clock_and_leftover_bits() {
        // 12 bits, most significant first, sent a little slow: each edge sets the clock again.
        let sent = json!({"type": "line", "bit": 21, "code": "manchester", "bits": 12, "order": "msb first", "data": "0xabc 0x123"});
        let runs: Vec<(u32, u64)> = crate::devices::waves(&sent)[0].1.iter().map(|&(v, n)| (v, u64::from(n))).collect();
        let l = Lines::new(&[(0, &runs)]);
        let read = |bits: u32| decode(&l, &json!({"type": "line", "line": 0, "bit": 20, "code": "manchester", "bits": bits, "order": "msb first"}), 0, l.len() + 100);
        assert_eq!(texts(&read(12)), ["abc", "123"]);
        assert_eq!(texts(&read(8)), ["ab", "c1", "23 '#'"]);
        assert_eq!(texts(&read(16)), ["abc1", "+8 bits"]);
        // The other polarity reads every bit inverted.
        let inverted = decode(&l, &json!({"type": "line", "line": 0, "bit": 20, "code": "manchester inverted", "bits": 12, "order": "msb first"}), 0, l.len());
        assert_eq!(texts(&inverted), ["543", "edc"]);
    }

    #[test]
    fn rows() {
        assert_eq!(row_bit(8), Some(8));
        assert_eq!(row_bit(110), Some(17));
        assert_eq!(row_bit(203), Some(23));
        assert_eq!(row_bit(400), None);
    }
}
