//! Timing contracts in the page: what `ferisc::timing` finds of a program
//! without running it (the step counts between the events of its timing,
//! on every path), the loader's check of a program against its contract
//! (`certify`, which refuses a program that would move a pin early or
//! late), and "make it late", which adds one step where a pin moves, for
//! the check to refuse.
//!
//! A contract as text: the allowed step counts, then optional parts after
//! `;`: `8, 9; after wait 3; data gaps; jump table`.

use ferisc::Program;
use ferisc::asm::listing;
use ferisc::isa::{Instr, MovDest, Op, OutDest, SetDest};
use ferisc::timing::{Contract, Timing, Violation, certify, intervals};
use serde_json::{Value, json};

/// The program of a built answer (`built` in lib.rs), from its listing,
/// which keeps the settings; else from its words.
pub fn program(built: &Value) -> Option<Program> {
    if let Some(Ok(p)) = built["listing"].as_str().map(ferisc::asm::assemble) {
        return Some(p);
    }
    let u8_of = |k: &str| built[k].as_u64().unwrap_or(0) as u8;
    Some(Program {
        instructions: built["words"].as_array()?.iter().map(|w| w.as_u64().unwrap_or(0) as u16).collect(),
        side_count: u8_of("side_count"),
        wrap_bottom: u8_of("wrap_bottom"),
        wrap_top: u8_of("wrap_top"),
        labels: Default::default(),
        origin: u8_of("origin"),
        config: Default::default(),
    })
}

/// What the walk found, for the page: `{intervals, after_wait,
/// data_dependent, computed_jump, text}`, `text` being the contract that
/// the program meets exactly.
pub fn timing(program: &Program) -> Value {
    let t = intervals(program);
    json!({
        "intervals": t.intervals, "after_wait": t.after_wait,
        "data_dependent": t.data_dependent, "computed_jump": t.computed_jump,
        "text": text(&t),
    })
}

/// A contract as text, from what a walk found.
pub fn text(t: &Timing) -> String {
    let list = |s: &std::collections::BTreeSet<u32>| s.iter().map(u32::to_string).collect::<Vec<_>>().join(", ");
    let mut parts = vec![list(&t.intervals)];
    if !t.after_wait.is_empty() {
        parts.push(format!("after wait {}", list(&t.after_wait)));
    }
    if t.data_dependent {
        parts.push("data gaps".into());
    }
    if t.computed_jump {
        parts.push("jump table".into());
    }
    parts.join("; ")
}

/// A contract from its text.
pub fn parse(text: &str) -> Result<Contract, String> {
    let mut c = Contract::default();
    let numbers = |s: &str| -> Result<Vec<u32>, String> {
        s.split([',', ' ']).filter(|n| !n.is_empty()).map(|n| n.parse().map_err(|_| format!("'{n}' is not a step count"))).collect()
    };
    for part in text.split(';').map(str::trim).filter(|p| !p.is_empty()) {
        let lower = part.to_lowercase();
        if let Some(rest) = lower.strip_prefix("after wait") {
            c.after_wait.extend(numbers(rest.trim_start_matches(':'))?);
        } else if lower.starts_with("data") {
            c.data_dependent = true;
        } else if lower.starts_with("jump") || lower.starts_with("computed") {
            c.computed_jump = true;
        } else {
            c.intervals.extend(numbers(&lower)?);
        }
    }
    Ok(c)
}

/// The check of a program against a contract: `{ok, got, note, accept,
/// path}`; `path` the addresses of the first violation. `step` is cycles a
/// step, for the times.
pub fn check(built: Option<&Value>, text: &str, step: u32) -> Value {
    let Some(p) = built.and_then(program) else {
        return json!({"ok": false, "got": "", "note": "this state machine runs nothing"});
    };
    let found = intervals(&p);
    let steps = |s: &std::collections::BTreeSet<u32>| {
        s.iter().map(|n| format!("{n} ({})", crate::timing::time(f64::from(n * step)))).collect::<Vec<_>>().join(", ")
    };
    let mut got = format!("steps between events: {}", steps(&found.intervals));
    if !found.after_wait.is_empty() {
        got += &format!("; after a wait: {}", steps(&found.after_wait));
    }
    if found.data_dependent {
        got += "; a loop with no event (a gap set by data)";
    }
    if text.trim().is_empty() {
        return json!({"ok": false, "got": got, "accept": self::text(&found), "note": "no contract yet: Accept takes the timing this program has"});
    }
    let contract = match parse(text) {
        Ok(c) => c,
        Err(e) => return json!({"ok": false, "got": got, "note": e}),
    };
    match certify(&p, &contract) {
        Ok(()) => json!({"ok": true, "got": got, "note": "certified: every path keeps the contract"}),
        Err(refusal) => {
            let first = &refusal.violations[0];
            let path = match first {
                Violation::Interval { path, .. } | Violation::AfterWait { path, .. } | Violation::DataDependent { path } => path.clone(),
                Violation::ComputedJump { at } => vec![*at],
            };
            let more = refusal.violations.len() - 1;
            json!({
                "ok": false, "got": got, "path": path, "accept": self::text(&found),
                "note": format!("refused: {first}{}", if more > 0 { format!(", and {more} more") } else { String::new() }),
            })
        }
    }
}

/// The program one step late where a pin moves: one more delay on the
/// first instruction of the main loop that writes pins (or changes the
/// side-set value) and has room for it. Its listing, or why not.
pub fn late(built: &Value) -> Result<(String, usize), String> {
    let mut p = program(built).ok_or("no program")?;
    let loop_start = usize::from(p.wrap_bottom.saturating_sub(p.origin));
    let order: Vec<usize> = (loop_start..p.instructions.len()).chain(0..loop_start).collect();
    for i in order {
        let Some(mut ins) = Instr::decode(p.instructions[i], p.side_count) else { continue };
        let writes = matches!(
            ins.op,
            Op::Out { dest: OutDest::Pins | OutDest::Pindirs, .. } | Op::Set { dest: SetDest::Pins | SetDest::Pindirs, .. } | Op::Mov { dest: MovDest::Pins, .. }
        );
        if !writes && ins.side.is_none() {
            continue;
        }
        ins.delay += 1;
        if let Ok(word) = ins.encode(p.side_count) {
            p.instructions[i] = word;
            let address = usize::from(p.origin) + i;
            return Ok((listing(&p), address));
        }
    }
    Err("no instruction that moves a pin has room for one more delay step".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ferisc::programs::uart;

    #[test]
    fn a_late_program_is_refused_where_it_is_late() {
        let p = uart::tx(8);
        let b = crate::built(&p, 0, Default::default());
        assert_eq!(b["timing"]["text"], "8");
        let ok = check(Some(&b), "8", 2);
        assert_eq!(ok["ok"], true, "{ok}");
        assert_eq!(ok["got"], "steps between events: 8 (266.7 ns)");
        let empty = check(Some(&b), "", 2);
        assert_eq!(empty["accept"], "8");
        // One step more where a pin moves: refused, and the path says where.
        let (text, address) = late(&b).expect("room for a delay");
        let late = ferisc::asm::assemble(&text).expect("the listing assembles");
        assert_eq!(late.instructions.len(), p.instructions.len());
        let lb = crate::built(&late, 0, Default::default());
        let c = check(Some(&lb), "8", 2);
        assert_eq!(c["ok"], false);
        assert!(c["note"].as_str().unwrap().starts_with("refused: events 9 steps apart"), "{c}");
        assert!(c["path"].as_array().unwrap().iter().any(|a| a == address), "{c} at {address}");
        assert_eq!(parse("8, 9; after wait: 3 4; data gaps; jump table").unwrap(), Contract::new(&[8, 9]).after_wait(&[3, 4]).data_dependent().computed_jump());
        assert!(parse("8; x").is_err());
    }
}
