//! The test bench: one run of a setup, from reset, with its stimulus and
//! what it should give. This is what the page reruns each time the program
//! changes, so a protocol is checked while it is written.
//!
//! Besides what [`Board::setup`] takes, the setup has:
//! - `run`: cycles to run after enabling;
//! - `device` and `device_auto`: a board device (devices.rs) that sends
//!   when the run starts, or one that answers (models.rs), on the board
//!   for the whole run;
//! - `decoders`: decoder setups (decode.rs);
//! - `checks`: what to expect, each `{kind, expect, ..}` with `expect` as
//!   words (`0x41 66 'hi'`):
//!   - `frames`: the values decoder number `decoder` reads on its lines;
//!   - `rx`: the words in RX FIFO `sm` after the run (`field`: `word`, or
//!     `top`/`low` for one byte of each word). Reading empties the FIFO.
//!   - `wave`: the levels of trace row `row` from the start of the run,
//!     as `level cycles, ..` (what the Levels device plays): a reference
//!     waveform, for a protocol no decoder knows. It answers `at`, the
//!     cycle of the first difference.
//!   - `memory`: the memory of the board device after the run, for a
//!     device that answers (models.rs), from address 0.
//!   - `contract`: the timing contract of state machine `sm`'s program,
//!     checked without running it on every path through the code, as the
//!     loader's `certify` does (contract.rs). It answers `path`, the
//!     addresses where the program first breaks it.
//!   - `timing`: rules on the times between edges, as a datasheet gives
//!     them (timing.rs), on pin `row` when a rule names none. It answers
//!     `rules`, what each found, and `at`/`span`, the first interval out.

use serde_json::{Value, json};

use crate::board::Board;
use crate::chip::Chip;
use crate::decode::{self, Levels, Snapshot};
use crate::host::reg;
use crate::{contract, devices, models, timing, words};

/// Runs the setup. `{errors}` when a program does not build; else
/// `{errors: [], programs, start, end, cycles, stopped, checks: [{ok, title,
/// expected, got, accept, note}]}`: the programs start at cycle `start` and
/// the run ends at `end`. A run that stops on the breakpoint checks
/// nothing, so the chip stays as it stopped.
pub fn run<C: Chip>(board: &mut Board<C>, config: &Value) -> Value {
    let errors = board.setup(config);
    if !errors.is_empty() {
        return json!({"errors": errors});
    }
    let start = board.chip.trace_written();
    // A device that answers is on the board for the whole run; one that
    // only sends plays its message when the run starts.
    let mut model = models::new(&config["device"]);
    if model.is_none() && config["device_auto"] == true && config["device"].is_object() {
        devices::play(&mut board.chip, &config["device"], 2);
    }
    let cycles = config["run"].as_u64().unwrap_or(1000) as u32;
    let bp = config["breakpoint"].as_array().map(|b| (b[0].as_u64().unwrap_or(0) as u8, b[1].as_u64().unwrap_or(0) as u8));
    let ran = match model.as_mut() {
        Some(m) => models::run(&mut board.chip, m.as_mut(), cycles, bp),
        None => board.chip.run(cycles, bp),
    };
    let end = board.chip.trace_written();
    let stopped = ran < cycles;
    let memory = model.as_ref().map(|m| m.memory());
    let checks: Vec<Value> = match stopped {
        true => Vec::new(),
        false => config["checks"].as_array().into_iter().flatten().map(|c| check(board, config, c, start, end, memory.as_deref())).collect(),
    };
    let device = model.map(|m| json!({"log": m.log(), "memory": show(&m.memory())}));
    json!({"errors": [], "programs": board.programs, "start": start, "end": end, "cycles": ran, "stopped": stopped, "checks": checks, "device": device})
}

fn check<C: Chip>(board: &mut Board<C>, config: &Value, c: &Value, start: u64, end: u64, memory: Option<&[u32]>) -> Value {
    if c["kind"] == "wave" {
        return wave(board, c, start, end);
    }
    if c["kind"] == "contract" {
        let sm = c["sm"].as_u64().unwrap_or(0) as usize & 3;
        let built = board.programs[sm].as_ref();
        let step = built.map_or(1, |b| (b["registers"]["clkdiv"].as_u64().unwrap_or(0) as u32 & 0xFFFF) + 1);
        let text = c["expect"].as_str().unwrap_or("");
        let mut r = contract::check(built, text, step);
        r["title"] = format!("SM{sm} timing contract").into();
        r["expected"] = text.trim().into();
        return r;
    }
    if c["kind"] == "timing" {
        let text = c["expect"].as_str().unwrap_or("");
        let trace = Snapshot::new(&board.chip, start.saturating_sub(1), end);
        let mut r = timing::check(&trace, text, c["row"].as_i64(), start, end);
        r["title"] = "timing".into();
        r["expected"] = text.trim().into();
        return r;
    }
    let expected = words::parse(c["expect"].as_str().unwrap_or(""));
    let mut note = String::new();
    let (title, got) = match c["kind"].as_str().unwrap_or("") {
        "frames" => {
            let k = c["decoder"].as_u64().unwrap_or(0) as usize;
            let Some(setup) = config["decoders"].get(k) else {
                return json!({"ok": false, "title": "decoder", "expected": show(&expected), "got": "", "note": "this decoder was removed"});
            };
            let end = board.chip.trace_written();
            let begin = end.saturating_sub(u64::from(board.chip.trace_capacity()));
            let frames = decode::decode(&Snapshot::new(&board.chip, begin, end), setup, begin, end);
            let bad = frames.iter().filter(|f| f.kind == "err").count();
            if bad > 0 {
                note = format!("{bad} frame{} with an error", if bad == 1 { "" } else { "s" });
            }
            let catalog = decode::catalog();
            let entry = catalog.as_array().into_iter().flatten().find(|d| d["type"] == setup["type"]);
            let name = entry.and_then(|d| d["name"].as_str()).unwrap_or("?");
            (format!("{name} frames"), frames.iter().filter_map(|f| f.value).collect::<Vec<u32>>())
        }
        "rx" => {
            let sm = c["sm"].as_u64().unwrap_or(0) as u8 & 3;
            let field = c["field"].as_str().unwrap_or("word");
            let mut got = Vec::new();
            while got.len() < 64 && !board.host().rx_empty(sm) {
                let w = board.host().read(reg::rxf(sm));
                got.push(match field {
                    "top" => w >> 24,
                    "low" => w & 0xFF,
                    _ => w,
                });
            }
            let what = match field {
                "top" => " top bytes",
                "low" => " low bytes",
                _ => "",
            };
            (format!("RX FIFO {sm}{what}"), got)
        }
        "memory" => match memory {
            Some(m) => ("device memory".to_string(), m.to_vec()),
            None => return json!({"ok": false, "title": "device memory", "expected": show(&expected), "got": "", "note": "the board device has no memory"}),
        },
        other => return json!({"ok": false, "title": other, "expected": "", "got": "", "note": "unknown check"}),
    };
    // A frame with an error has no value: it fails the check when a value
    // is missing for it, and is only a remark when it is not (a DMX break).
    if got != expected {
        note = match got.iter().zip(&expected).position(|(a, b)| a != b) {
            Some(i) => format!("differs at #{}", i + 1),
            None if got.len() < expected.len() => format!("{} of {} received", got.len(), expected.len()),
            None => format!("{} more than expected", got.len() - expected.len()),
        } + if note.is_empty() { "" } else { ", " } + &note;
    }
    json!({
        "ok": got == expected, "title": title,
        "expected": show(&expected), "got": show(&got), "accept": source(&got), "note": note,
    })
}

/// The levels of a row over the run against a reference, cycle by cycle
/// over what both cover.
fn wave<C: Chip>(board: &Board<C>, c: &Value, start: u64, end: u64) -> Value {
    let row = c["row"].as_i64().unwrap_or(0);
    let trace = Snapshot::new(&board.chip, start, end);
    let mut got: Vec<(u32, u64)> = Vec::new();
    for cycle in start..end {
        let v = trace.level(row, cycle);
        match got.last_mut() {
            Some(last) if last.0 == v => last.1 += 1,
            _ => got.push((v, 1)),
        }
    }
    let numbers = words::parse(c["expect"].as_str().unwrap_or(""));
    let expected: Vec<(u32, u64)> = numbers.chunks_exact(2).map(|w| (w[0] & 1, u64::from(w[1]))).collect();
    // The first cycle where the two differ.
    let mut differs = None;
    let (mut i, mut j, mut at, mut left) = (0, 0, 0u64, (0u64, 0u64));
    while i < got.len() && j < expected.len() {
        if left.0 == 0 {
            left.0 = got[i].1;
        }
        if left.1 == 0 {
            left.1 = expected[j].1;
        }
        if got[i].0 != expected[j].0 {
            differs = Some((at, got[i].0));
            break;
        }
        let step = left.0.min(left.1);
        at += step;
        left = (left.0 - step, left.1 - step);
        i += usize::from(left.0 == 0);
        j += usize::from(left.1 == 0);
    }
    let describe = |runs: &[(u32, u64)]| match runs.len() {
        0 => "nothing".to_string(),
        n => format!("{} edge{} in {} cycles", n - 1, if n == 2 { "" } else { "s" }, runs.iter().map(|r| r.1).sum::<u64>()),
    };
    let note = match differs {
        _ if expected.is_empty() => "no reference yet: accept records this waveform".to_string(),
        Some((n, level)) => format!("differs {:.2} µs after the start (cycle {n}): {level}, expected {}", n as f64 / 60.0, 1 - level),
        None => String::new(),
    };
    let accept: Vec<String> = got.iter().map(|(v, n)| format!("{v} {n}")).collect();
    json!({
        "ok": !expected.is_empty() && differs.is_none(), "title": "waveform",
        "expected": describe(&expected), "got": describe(&got), "accept": accept.join(", "), "note": note,
        "at": differs.map(|d| start + d.0),
    })
}

/// Words as text that `words::parse` reads back: what a check's `expect`
/// becomes when the person accepts what they got.
pub fn source(values: &[u32]) -> String {
    let plain = |v: &u32| (32..127).contains(v) && *v != u32::from(b'\'');
    if values.len() > 1 && values.iter().all(plain) {
        format!("'{}'", values.iter().map(|&v| char::from(v as u8)).collect::<String>())
    } else {
        values.iter().map(|v| if *v < 256 { format!("0x{v:02x}") } else { format!("0x{v:08x}") }).collect::<Vec<_>>().join(" ")
    }
}

/// Words for a person: hex, and the text when they are all characters.
pub fn show(values: &[u32]) -> String {
    if values.is_empty() {
        return "nothing".into();
    }
    let digits = if values.iter().all(|&v| v < 256) { 2 } else { 8 };
    let hex: Vec<String> = values.iter().map(|v| format!("{v:0digits$x}")).collect();
    let printable = |v: &u32| (32..127).contains(v) || *v == 10;
    if digits == 2 && values.len() > 1 && values.iter().all(printable) {
        let text: String = values.iter().map(|&v| if v == 10 { "\\n".to_string() } else { char::from(v as u8).to_string() }).collect();
        format!("{}  '{text}'", hex.join(" "))
    } else {
        hex.join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_for_a_person() {
        assert_eq!(show(&[]), "nothing");
        assert_eq!(show(&[0x68, 0x69, 10]), "68 69 0a  'hi\\n'");
        assert_eq!(show(&[5, 12]), "05 0c");
        assert_eq!(show(&[0x1234]), "00001234");
        for v in [vec![0x68, 0x69], vec![0x68, 10], vec![5], vec![0x1234_5678, 1], vec![]] {
            assert_eq!(words::parse(&source(&v)), v);
        }
    }
}
