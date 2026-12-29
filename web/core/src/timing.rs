//! Timing rules: what a datasheet says of a protocol's timing, checked on
//! every occurrence in a run. One rule a line (or `;` between rules):
//!
//! ```text
//! high >= 4us                     every high pulse of the check's pin
//! t_low: scl low >= 4.7us         a name, then any pin
//! gpio8 period = 1.6us ± 2%       rise to the next rise
//! cs- -> sck+ >= 100ns            from each falling CS to the next SCK rise
//! sck- -> cs+ 50ns..1us           a range
//! gpio9 edges = 16                how many edges (rises, falls) in the run
//! break: longest low >= 88us      only the longest (or shortest) one
//! period <= 100 kHz               a frequency for a time
//! ```
//!
//! A pulse or an interval counts only when both its edges are in the run.
//! Times are cycles of the 60 MHz clock when they have no unit; `=` alone
//! allows half a cycle. Pins: `gpio8` (or `GPIO 8 out`, `out8`, `uo0`) is
//! what the chip drives, `in8` (`GPIO 8 in`, `ui3`) what it reads, `sck`,
//! `cs`, `mosi`, `miso` the host's lines, `irq0`..`irq7` the flags. A rule
//! with no pin is about the check's own pin.

use serde_json::{Value, json};

use crate::decode::Levels;

/// The chip's clock: cycles per microsecond.
const PER_US: f64 = 60.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Dir {
    Rise,
    Fall,
    Any,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Edge {
    row: i64,
    dir: Dir,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum What {
    /// From an edge to the first given edge after it.
    Between(Edge, Edge),
    /// How many edges.
    Count(Edge),
}

/// Bounds in cycles (or a count), each with whether it is strict.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
struct Limit {
    min: Option<(f64, bool)>,
    max: Option<(f64, bool)>,
}

impl Limit {
    fn holds(&self, v: f64) -> bool {
        let lo = self.min.is_none_or(|(m, strict)| if strict { v > m } else { v >= m - 1e-9 });
        let hi = self.max.is_none_or(|(m, strict)| if strict { v < m } else { v <= m + 1e-9 });
        lo && hi
    }

    fn text(&self, count: bool) -> String {
        let t = |v: f64| if count { format!("{v}") } else { time(v) };
        match (self.min, self.max) {
            (Some((a, _)), Some((b, _))) if (a - b).abs() < 1e-9 => format!("= {}", t(a)),
            (Some((a, _)), Some((b, _))) if count => format!("{a}..{b}"),
            (Some((a, _)), Some((b, _))) => span(a, b),
            (Some((a, s)), None) => format!("{} {}", if s { ">" } else { "≥" }, t(a)),
            (None, Some((b, s))) => format!("{} {}", if s { "<" } else { "≤" }, t(b)),
            (None, None) => "anything".into(),
        }
    }
}

/// Which intervals a rule holds for: each, or only the longest or the
/// shortest (a DMX break is the longest low).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Which {
    Each,
    Longest,
    Shortest,
}

#[derive(Debug, PartialEq)]
pub struct Rule {
    name: String,
    which: Which,
    what: What,
    limit: Limit,
}

/// A time in cycles for a person: ns under a microsecond, else µs.
pub fn time(cycles: f64) -> String {
    let us = cycles / PER_US;
    if us.abs() < 1.0 {
        format!("{:.1}", us * 1000.0).trim_end_matches(".0").to_string() + " ns"
    } else if us.abs() < 1000.0 {
        trim(format!("{us:.3}")) + " µs"
    } else {
        trim(format!("{:.3}", us / 1000.0)) + " ms"
    }
}

/// `a..b` with the unit once when both have the same.
fn span(a: f64, b: f64) -> String {
    let (x, y) = (time(a), time(b));
    match (x.rsplit_once(' '), y.rsplit_once(' ')) {
        (Some((n, u)), Some((_, v))) if u == v => format!("{n}..{y}"),
        _ => format!("{x}..{y}"),
    }
}

fn trim(s: String) -> String {
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Word(String),
    /// A pin with an edge: `cs-`, `sck+`, `gpio8*`.
    Edge(String, Dir),
    Num(f64),
    Op(&'static str),
}

fn tokens(text: &str) -> Result<Vec<Tok>, String> {
    let s: Vec<char> = text.to_lowercase().replace("+/-", "±").replace("+-", "±").chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        if c.is_whitespace() || c == ',' {
            i += 1;
        } else if c.is_ascii_alphabetic() || c == '_' || c == 'µ' || c == 'μ' {
            let b = i;
            while i < s.len() && (s[i].is_ascii_alphanumeric() || s[i] == '_' || s[i] == 'µ' || s[i] == 'μ') {
                i += 1;
            }
            let word: String = s[b..i].iter().collect();
            // An edge suffix, unless it starts an arrow.
            let dir = match (s.get(i), s.get(i + 1)) {
                (Some('+'), _) => Some(Dir::Rise),
                (Some('-'), Some('>')) => None,
                (Some('-'), _) => Some(Dir::Fall),
                (Some('*'), _) => Some(Dir::Any),
                _ => None,
            };
            match dir {
                Some(d) => {
                    i += 1;
                    out.push(Tok::Edge(word, d));
                }
                None => out.push(Tok::Word(word)),
            }
        } else if c.is_ascii_digit() || (c == '.' && s.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            let b = i;
            while i < s.len() && (s[i].is_ascii_digit() || (s[i] == '.' && s.get(i + 1) != Some(&'.'))) {
                i += 1;
            }
            let n: String = s[b..i].iter().collect();
            out.push(Tok::Num(n.parse().map_err(|_| format!("{n} is not a number"))?));
        } else {
            let two: String = s[i..(i + 2).min(s.len())].iter().collect();
            let (op, n) = match (two.as_str(), c) {
                (">=", _) => (">=", 2),
                ("<=", _) => ("<=", 2),
                ("->", _) => ("->", 2),
                ("..", _) => ("..", 2),
                ("==", _) => ("=", 2),
                (_, '≥') => (">=", 1),
                (_, '≤') => ("<=", 1),
                (_, '→') => ("->", 1),
                (_, '>') => (">", 1),
                (_, '<') => ("<", 1),
                (_, '=') => ("=", 1),
                (_, '±') => ("±", 1),
                (_, '%') => ("%", 1),
                (_, '+') => ("+", 1),
                (_, '-') => ("-", 1),
                (_, '*') => ("*", 1),
                _ => return Err(format!("'{c}' is not understood")),
            };
            i += n;
            out.push(Tok::Op(op));
        }
    }
    Ok(out)
}

/// The row of a pin name, as the trace rows of decode.rs.
fn row_of(name: &str) -> Option<i64> {
    let num = |s: &str| s.parse::<i64>().ok();
    let name = name.strip_prefix("host").unwrap_or(name);
    match name {
        "sck" => return Some(200),
        "cs" => return Some(201),
        "mosi" => return Some(202),
        "miso" => return Some(203),
        _ => {}
    }
    if let Some(n) = name.strip_prefix("irq").and_then(num) {
        return (0..8).contains(&n).then_some(300 + n);
    }
    if let Some(rest) = name.strip_prefix("gpio") {
        if let Some(n) = rest.strip_suffix("in").and_then(num) {
            return (8..=12).contains(&n).then_some(100 + n);
        }
        let n = num(rest.strip_suffix("out").unwrap_or(rest))?;
        return (0..=14).contains(&n).then_some(n);
    }
    if let Some(n) = name.strip_prefix("uio").and_then(num) {
        return (0..8).contains(&n).then_some(n);
    }
    if let Some(n) = name.strip_prefix("uo").or(name.strip_prefix("out_")).and_then(num) {
        return (0..7).contains(&n).then_some(8 + n);
    }
    if let Some(n) = name.strip_prefix("ui").and_then(num) {
        return (3..=7).contains(&n).then_some(105 + n);
    }
    if let Some(n) = name.strip_prefix("out").and_then(num) {
        return (0..=14).contains(&n).then_some(n);
    }
    if let Some(n) = name.strip_prefix("in").and_then(num) {
        return (8..=12).contains(&n).then_some(100 + n);
    }
    None
}

/// `GPIO 8 out` as one name: joins `gpio`, a number and `in`/`out`.
fn join_names(toks: Vec<Tok>) -> Vec<Tok> {
    let mut out: Vec<Tok> = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        if let (Tok::Word(w), Some(Tok::Num(n))) = (&toks[i], toks.get(i + 1))
            && matches!(w.as_str(), "gpio" | "irq" | "uio" | "uo" | "ui")
            && n.fract() == 0.0
        {
            let base = format!("{w}{n}");
            match toks.get(i + 2) {
                Some(Tok::Word(x)) if x == "in" || x == "out" => {
                    out.push(Tok::Word(base + x));
                    i += 3;
                }
                Some(Tok::Edge(x, d)) if x == "in" || x == "out" => {
                    out.push(Tok::Edge(base + x, *d));
                    i += 3;
                }
                Some(Tok::Op(o @ ("+" | "-" | "*"))) if !matches!(toks.get(i + 3), Some(Tok::Op(">"))) => {
                    let d = match *o {
                        "+" => Dir::Rise,
                        "-" => Dir::Fall,
                        _ => Dir::Any,
                    };
                    out.push(Tok::Edge(base, d));
                    i += 3;
                }
                _ => {
                    out.push(Tok::Word(base));
                    i += 2;
                }
            }
            continue;
        }
        out.push(toks[i].clone());
        i += 1;
    }
    out
}

/// A time (or a frequency, as its period) in cycles, from `toks[*i]`;
/// true when it was a frequency, so the comparisons turn round.
fn quantity(toks: &[Tok], i: &mut usize, count: bool) -> Result<(f64, bool), String> {
    let Some(Tok::Num(v)) = toks.get(*i) else {
        return Err("a time is missing".into());
    };
    *i += 1;
    if count {
        return Ok((*v, false));
    }
    let unit = match toks.get(*i) {
        Some(Tok::Word(u)) => u.as_str(),
        _ => "",
    };
    let (cycles, freq) = match unit {
        "" | "c" | "cy" | "cyc" | "cycle" | "cycles" => (*v, false),
        "ps" => (v * PER_US / 1e6, false),
        "ns" => (v * PER_US / 1e3, false),
        "us" | "µs" | "μs" => (v * PER_US, false),
        "ms" => (v * PER_US * 1e3, false),
        "s" => (v * PER_US * 1e6, false),
        "hz" => (PER_US * 1e6 / v, true),
        "khz" => (PER_US * 1e3 / v, true),
        "mhz" => (PER_US / v, true),
        "bps" | "baud" => (PER_US * 1e6 / v, true),
        "kbps" | "kbaud" => (PER_US * 1e3 / v, true),
        "mbps" | "mbaud" => (PER_US / v, true),
        other => return Err(format!("'{other}' is not a unit (cycles, ns, us, ms, Hz, kHz, MHz)")),
    };
    if !unit.is_empty() {
        *i += 1;
    }
    Ok((cycles, freq))
}

fn limit(toks: &[Tok], mut i: usize, count: bool) -> Result<Limit, String> {
    let mut l = Limit::default();
    let op = match toks.get(i) {
        Some(Tok::Op(o @ (">=" | "<=" | ">" | "<" | "="))) => {
            i += 1;
            *o
        }
        Some(Tok::Word(w)) if w == "in" || w == "between" => {
            i += 1;
            "range"
        }
        Some(Tok::Num(_)) => "range",
        None => return Err("a limit is missing: >= 4us, <= 1ms, = 1.6us ± 2%, 1us..2us".into()),
        Some(t) => return Err(format!("a limit should follow, not {}", show(t))),
    };
    let (a, fa) = quantity(toks, &mut i, count)?;
    match op {
        ">=" | ">" | "<=" | "<" => {
            // A frequency at least f is a period at most 1/f.
            let up = matches!(op, ">=" | ">") != fa;
            let strict = op.len() == 1;
            if up { l.min = Some((a, strict)) } else { l.max = Some((a, strict)) }
        }
        "=" => {
            let tol = match toks.get(i) {
                Some(Tok::Op("±")) => {
                    i += 1;
                    let Some(Tok::Num(t)) = toks.get(i) else { return Err("a tolerance is missing after ±".into()) };
                    if let Some(Tok::Op("%")) = toks.get(i + 1) {
                        i += 2;
                        a * t / 100.0
                    } else {
                        let (t, _) = quantity(toks, &mut i, count)?;
                        t
                    }
                }
                _ if count => 0.0,
                _ => 0.5,
            };
            l.min = Some((a - tol, false));
            l.max = Some((a + tol, false));
        }
        _ => {
            match toks.get(i) {
                Some(Tok::Op("..")) | Some(Tok::Op("-")) => i += 1,
                Some(Tok::Word(w)) if w == "and" || w == "to" => i += 1,
                _ => return Err("a range is two times: 1us..2us".into()),
            }
            let (b, _) = quantity(toks, &mut i, count)?;
            l.min = Some((a.min(b), false));
            l.max = Some((a.max(b), false));
        }
    }
    if let Some(t) = toks.get(i) {
        return Err(format!("{} is left over", show(t)));
    }
    Ok(l)
}

fn show(t: &Tok) -> String {
    match t {
        Tok::Word(w) => format!("'{w}'"),
        Tok::Edge(w, d) => format!("'{w}{}'", match d { Dir::Rise => "+", Dir::Fall => "-", Dir::Any => "*" }),
        Tok::Num(n) => format!("{n}"),
        Tok::Op(o) => format!("'{o}'"),
    }
}

/// One rule; `row` is the check's own pin, for a rule that names none.
fn rule(line: &str, row: Option<i64>) -> Result<Rule, String> {
    let (name, body) = match line.split_once(':') {
        Some((n, b)) if !n.trim().is_empty() && !n.contains(['<', '>', '=', '±']) => (n.trim().to_string(), b),
        _ => (String::new(), line),
    };
    let toks = join_names(tokens(body)?);
    let pin = |w: &str| row_of(w).ok_or_else(|| format!("'{w}' is not a pin (gpio8, in8, sck, cs, mosi, miso, irq0)"));
    let own = || row.ok_or_else(|| "say which pin: gpio8 high >= 4us".to_string());
    let mut i = 0;
    let which = match toks.first() {
        Some(Tok::Word(w)) if w == "longest" || w == "max" => Which::Longest,
        Some(Tok::Word(w)) if w == "shortest" || w == "min" => Which::Shortest,
        _ => Which::Each,
    };
    if which != Which::Each {
        i = 1;
    }
    // The pin, when the rule starts with one.
    let mut subject = None;
    if let Some(Tok::Word(w)) = toks.get(i)
        && !matches!(w.as_str(), "high" | "low" | "period" | "edges" | "rises" | "falls")
    {
        subject = Some(pin(w)?);
        i += 1;
    }
    let edge = |t: &Tok| -> Result<Edge, String> {
        match t {
            Tok::Edge(w, d) => Ok(Edge { row: pin(w)?, dir: *d }),
            other => Err(format!("an edge should be here (cs-, sck+), not {}", show(other))),
        }
    };
    let what = match toks.get(i) {
        Some(Tok::Word(w)) => {
            let r = match subject {
                Some(r) => r,
                None => own()?,
            };
            let (rise, fall) = (Edge { row: r, dir: Dir::Rise }, Edge { row: r, dir: Dir::Fall });
            i += 1;
            match w.as_str() {
                "high" => What::Between(rise, fall),
                "low" => What::Between(fall, rise),
                "period" => What::Between(rise, rise),
                "edges" => What::Count(Edge { row: r, dir: Dir::Any }),
                "rises" => What::Count(rise),
                "falls" => What::Count(fall),
                other => return Err(format!("'{other}': say high, low, period, edges, or an interval cs- -> sck+")),
            }
        }
        Some(t @ Tok::Edge(..)) if subject.is_none() => {
            let from = edge(t)?;
            let Some(Tok::Op("->")) = toks.get(i + 1) else {
                return Err("an interval is two edges with -> between them: cs- -> sck+".into());
            };
            let to = edge(toks.get(i + 2).ok_or("the second edge is missing")?)?;
            i += 3;
            What::Between(from, to)
        }
        _ if subject.is_some() => return Err("say what of the pin: high, low, period or edges".into()),
        None => return Err("an empty rule".into()),
        Some(t) => return Err(format!("a rule starts with a pin or an edge, not {}", show(t))),
    };
    if which != Which::Each && matches!(what, What::Count(_)) {
        return Err("longest and shortest are for times, not counts".into());
    }
    let limit = limit(&toks, i, matches!(what, What::Count(_)))?;
    Ok(Rule { name, which, what, limit })
}

/// The rules of a check, or the first line that does not read.
pub fn parse(text: &str, row: Option<i64>) -> Result<Vec<Rule>, String> {
    text.split(['\n', ';'])
        .map(|l| l.split('#').next().unwrap_or("").trim())
        .enumerate()
        .filter(|(_, l)| !l.is_empty())
        .map(|(n, l)| rule(l, row).map_err(|e| format!("rule {}: {e}", n + 1)))
        .collect()
}

/// Edges of a row in [begin, end), each (cycle, rising).
fn edges(levels: &impl Levels, row: i64, begin: u64, end: u64) -> Vec<(u64, bool)> {
    let mut out = Vec::new();
    let mut prev = levels.level(row, begin.saturating_sub(1));
    for c in begin..end {
        let v = levels.level(row, c);
        if v != prev {
            out.push((c, v == 1));
        }
        prev = v;
    }
    out
}

fn matches(dir: Dir, rising: bool) -> bool {
    match dir {
        Dir::Rise => rising,
        Dir::Fall => !rising,
        Dir::Any => true,
    }
}

/// What a rule found in a run: `{text, ok, at, span}`.
fn judge(rule: &Rule, levels: &impl Levels, begin: u64, end: u64) -> Value {
    let name = if rule.name.is_empty() { String::new() } else { format!("{}: ", rule.name) };
    let of = |e: Edge| -> Vec<u64> { edges(levels, e.row, begin, end).into_iter().filter(|&(_, r)| matches(e.dir, r)).map(|(c, _)| c).collect() };
    match rule.what {
        What::Count(e) => {
            let n = of(e).len() as f64;
            let ok = rule.limit.holds(n);
            let text = format!("{name}{n} edges{}", if ok { String::new() } else { format!(", needs {}", rule.limit.text(true)) });
            json!({"ok": ok, "text": text, "at": null})
        }
        What::Between(a, b) => {
            let (from, to) = (of(a), of(b));
            let mut seen: Vec<(u64, u64)> = Vec::new();
            let mut j = 0;
            for &t in &from {
                while j < to.len() && to[j] <= t {
                    j += 1;
                }
                if let Some(&u) = to.get(j) {
                    seen.push((t, u));
                }
            }
            if seen.is_empty() {
                return json!({"ok": false, "text": format!("{name}never seen in the run"), "at": null});
            }
            let len = |&(t, u): &(u64, u64)| (u - t) as f64;
            let pick = |longest: bool| seen.iter().copied().reduce(|a, b| if (len(&b) > len(&a)) == longest && len(&b) != len(&a) { b } else { a });
            match rule.which {
                Which::Each => {}
                Which::Longest => seen = pick(true).into_iter().collect(),
                Which::Shortest => seen = pick(false).into_iter().collect(),
            }
            let (lo, hi) = seen.iter().map(len).fold((f64::MAX, f64::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)));
            let range = if lo == hi { time(lo) } else { span(lo, hi) };
            let n = seen.len();
            match seen.iter().find(|s| !rule.limit.holds(len(s))) {
                None if rule.which != Which::Each => json!({"ok": true, "text": format!("{name}{range}"), "at": null}),
                None => json!({"ok": true, "text": format!("{name}{range} over {n}"), "at": null}),
                Some(&(t, u)) => {
                    let bad = seen.iter().filter(|s| !rule.limit.holds(len(s))).count();
                    let out = if rule.which == Which::Each { format!(" ({bad} of {n} out)") } else { String::new() };
                    json!({
                        "ok": false, "at": t, "span": [t, u],
                        "text": format!("{name}{} at {} after the start, needs {}{out}",
                            time((u - t) as f64), time((t - begin) as f64), rule.limit.text(false)),
                    })
                }
            }
        }
    }
}

/// Checks the rules of `text` on [begin, end): `{ok, got, note, rules, at, span}`.
pub fn check(levels: &impl Levels, text: &str, row: Option<i64>, begin: u64, end: u64) -> Value {
    let rules = match parse(text, row) {
        Ok(r) => r,
        Err(e) => return json!({"ok": false, "got": "", "note": e, "rules": [], "at": null}),
    };
    if rules.is_empty() {
        return json!({
            "ok": false, "got": "", "rules": [], "at": null,
            "note": "no rule yet: Accept proposes the times this run gave",
            "accept": row.map(|r| propose(levels, r, begin, end)),
        });
    }
    let judged: Vec<Value> = rules.iter().map(|r| judge(r, levels, begin, end)).collect();
    let bad: Vec<&Value> = judged.iter().filter(|j| j["ok"] != true).collect();
    let first = bad.first();
    json!({
        "ok": bad.is_empty(),
        "got": format!("{} of {} rule{} hold", judged.len() - bad.len(), judged.len(), if judged.len() == 1 { "" } else { "s" }),
        "note": first.map(|j| j["text"].as_str().unwrap_or("").to_string()).unwrap_or_default(),
        "at": first.map(|j| j["at"].clone()).unwrap_or(Value::Null),
        "span": first.map(|j| j["span"].clone()).unwrap_or(Value::Null),
        "rules": judged,
    })
}

/// A bound for a person, rounded away from the times it must hold: whole
/// ns under a microsecond, else hundredths of a µs.
fn bound(cycles: u64, up: bool) -> String {
    let ns = cycles as f64 * 1000.0 / PER_US;
    let round = |v: f64| if up { v.ceil() } else { v.floor() };
    if ns < 1000.0 {
        format!("{}ns", round(ns - 1e-9 * if up { 1.0 } else { -1.0 }))
    } else {
        trim(format!("{:.2}", round(ns / 10.0 - 1e-9 * if up { 1.0 } else { -1.0 }) / 100.0)) + "us"
    }
}

/// Rules that a run passes, as a start: the high and low times of a pin,
/// or its edge count when it has no whole pulse.
pub fn propose(levels: &impl Levels, row: i64, begin: u64, end: u64) -> String {
    let e = edges(levels, row, begin, end);
    let mut out = Vec::new();
    for (word, rising) in [("high", true), ("low", false)] {
        let lens: Vec<u64> = e.windows(2).filter(|w| w[0].1 == rising).map(|w| w[1].0 - w[0].0).collect();
        let (Some(&lo), Some(&hi)) = (lens.iter().min(), lens.iter().max()) else { continue };
        out.push(format!("{word} {}..{}", bound(lo, false), bound(hi, true)));
    }
    if out.is_empty() {
        out.push(format!("edges = {}", e.len()));
    }
    out.join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rows as lists of (cycle, level) changes, level 0 before the first.
    struct Lines(Vec<(i64, Vec<(u64, u32)>)>);
    impl Levels for Lines {
        fn level(&self, row: i64, cycle: u64) -> u32 {
            let Some((_, ch)) = self.0.iter().find(|(r, _)| *r == row) else { return 0 };
            ch.iter().take_while(|(c, _)| *c <= cycle).last().map_or(0, |x| x.1)
        }
    }

    #[test]
    fn rules_read_like_a_datasheet() {
        let r = parse("t_low: scl low >= 4.7us", None);
        assert!(r.is_err(), "scl is no pin here");
        let r = parse("t_low: gpio9 low >= 4.7us; GPIO 8 out period = 1.6us ± 2%\n cs- -> sck+ 100ns..1us # setup", None).unwrap();
        assert_eq!(r[0].name, "t_low");
        assert_eq!(r[0].what, What::Between(Edge { row: 9, dir: Dir::Fall }, Edge { row: 9, dir: Dir::Rise }));
        assert_eq!(r[0].limit.min, Some((282.0, false)));
        assert_eq!(r[1].what, What::Between(Edge { row: 8, dir: Dir::Rise }, Edge { row: 8, dir: Dir::Rise }));
        let (lo, hi) = (r[1].limit.min.unwrap().0, r[1].limit.max.unwrap().0);
        assert!((lo - 94.08).abs() < 1e-6 && (hi - 97.92).abs() < 1e-6);
        assert_eq!(r[2].what, What::Between(Edge { row: 201, dir: Dir::Fall }, Edge { row: 200, dir: Dir::Rise }));
        assert_eq!(r[2].limit, Limit { min: Some((6.0, false)), max: Some((60.0, false)) });
        // The check's own pin, counts, frequencies, GPIO 8 in.
        let r = parse("high > 10; edges = 16; period <= 100 kHz; GPIO 8 in+ -> gpio 9- < 2us", Some(12)).unwrap();
        assert_eq!(r[0].limit.min, Some((10.0, true)));
        assert_eq!(r[1].what, What::Count(Edge { row: 12, dir: Dir::Any }));
        assert_eq!(r[1].limit, Limit { min: Some((16.0, false)), max: Some((16.0, false)) });
        assert_eq!(r[2].limit, Limit { min: Some((600.0, false)), max: None });
        assert_eq!(r[3].what, What::Between(Edge { row: 108, dir: Dir::Rise }, Edge { row: 9, dir: Dir::Fall }));
        for (bad, says) in [("high", "a limit is missing"), ("gpio8 >= 3", "say what of the pin"), ("high >= 3 parsecs", "not a unit"), ("gpio99 high > 1", "not a pin"), ("cs- sck+ > 1", "->")] {
            let e = parse(bad, Some(8)).unwrap_err();
            assert!(e.contains(says), "{bad}: {e}");
        }
    }

    #[test]
    fn every_occurrence_is_checked_and_the_first_miss_is_found() {
        // GPIO 8: high 10 cycles, low 20, high 12, low 20, high 10.
        let pin = Lines(vec![(8, vec![(100, 1), (110, 0), (130, 1), (142, 0), (162, 1), (172, 0)])]);
        let c = check(&pin, "high 10..12; low = 20; period = 32 ± 1", None, 50, 300);
        assert_eq!(c["ok"], false, "{c}");
        let c = check(&pin, "gpio8 high 10..12; gpio8 low = 20; gpio8 period 30..32; gpio8 edges = 6", None, 50, 300);
        assert_eq!(c["ok"], true, "{c}");
        assert_eq!(c["got"], "4 of 4 rules hold");
        assert_eq!(c["rules"][0]["text"], "166.7..200 ns over 3");
        let c = check(&pin, "high <= 11", Some(8), 50, 300);
        assert_eq!(c["ok"], false);
        assert_eq!(c["at"], 130);
        assert_eq!(c["span"], json!([130, 142]));
        assert_eq!(c["note"], "200 ns at 1.333 µs after the start, needs ≤ 183.3 ns (1 of 3 out)");
        // A pulse cut by the end of the run is not one.
        let c = check(&pin, "high 10..12", Some(8), 50, 170);
        assert_eq!(c["rules"][0]["text"], "166.7..200 ns over 2", "{c}");
        let c = check(&pin, "longest high <= 12; shortest low = 20; T0H, T1H: max gpio8 high 1..10", Some(8), 50, 300);
        assert_eq!(c["rules"][0]["text"], "200 ns", "{c}");
        assert_eq!(c["rules"][2]["text"], "T0H, T1H: 200 ns at 1.333 µs after the start, needs 16.7..166.7 ns", "{c}");
        let c = check(&pin, "gpio9 high > 1", None, 50, 300);
        assert_eq!(c["rules"][0]["text"], "never seen in the run");
        // Nothing yet: a proposal that passes.
        let c = check(&pin, "  ", Some(8), 50, 300);
        assert_eq!(c["accept"], "high 166ns..200ns; low 333ns..334ns");
        assert_eq!(bound(24, false), "400ns");
        assert_eq!(bound(56, true), "934ns");
        assert_eq!(bound(240, true), "4us");
        assert_eq!(bound(8040, true), "134us");
        assert_eq!(bound(123, true), "2.05us");
        assert_eq!(bound(128, false), "2.13us");
        assert_eq!(check(&pin, c["accept"].as_str().unwrap(), Some(8), 50, 300)["ok"], true);
    }

    #[test]
    fn an_interval_between_two_pins() {
        let lines = Lines(vec![(201, vec![(0, 1), (100, 0), (400, 1)]), (200, vec![(130, 1), (150, 0), (170, 1), (190, 0)])]);
        let c = check(&lines, "setup: cs- -> sck+ >= 500ns; hold: sck- -> cs+ >= 3us", None, 10, 500);
        assert_eq!(c["ok"], true, "{c}");
        assert_eq!(c["rules"][0]["text"], "setup: 500 ns over 1");
        let c = check(&lines, "cs- -> sck+ >= 1us", None, 10, 500);
        assert_eq!(c["note"], "500 ns at 1.5 µs after the start, needs ≥ 1 µs (1 of 1 out)");
    }
}
