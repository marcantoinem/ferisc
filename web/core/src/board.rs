//! A board: the chip, its host, the programs of the four state machines
//! and the pads around it. `setup` loads it like the tests do (reset, pads,
//! load, configure, start-up instructions, TX words, enable); `console`
//! runs the host console's commands.

use serde_json::{Value, json};

use crate::chip::Chip;
use crate::host::{Host, reg};
use crate::words::{self, hex};

/// Rust programs build with cargo, on the build server (web/server).
pub const NO_SERVER: &str = "Rust builds with cargo on the build server (web/server), which this page cannot reach. \
                             Open the page from the server, or switch this state machine to assembly.";

pub struct Board<C: Chip> {
    pub chip: C,
    /// The program of each state machine, as `crate::built` gives it.
    pub programs: [Option<Value>; 4],
}

fn error(sm: u64, line: u64, message: impl Into<String>) -> Value {
    json!({"sm": sm, "line": line, "column": 0, "message": message.into()})
}

fn u(v: &Value) -> u32 {
    v.as_u64().unwrap_or(0) as u32
}

impl<C: Chip> Board<C> {
    pub fn new(chip: C) -> Self {
        Board { chip, programs: [None, None, None, None] }
    }

    pub fn host(&mut self) -> Host<'_, C> {
        Host { chip: &mut self.chip }
    }

    /// `config`: {sms: [{sm, lang, program, clkdiv, pins, init, built?}],
    /// pads: [{gpio, mode, source, half, phase}], tx: [{sm, words | text}], enable,
    /// trace}. `built` is a program the build server made. Returns the
    /// errors, each with its state machine; nothing is loaded if any.
    pub fn setup(&mut self, config: &Value) -> Vec<Value> {
        let mut errors = Vec::new();
        let mut built = Vec::new();
        for s in config["sms"].as_array().into_iter().flatten() {
            let sm = s["sm"].as_u64().unwrap_or(0);
            let program = if !s["built"].is_null() {
                s["built"].clone()
            } else if s["lang"] == "rust" {
                json!({"ok": false, "errors": [{"line": 0, "column": 0, "message": NO_SERVER}]})
            } else {
                crate::assemble(s)
            };
            if program["ok"] != true {
                for e in program["errors"].as_array().into_iter().flatten() {
                    let mut e = e.clone();
                    e["sm"] = json!(sm);
                    errors.push(e);
                }
                continue;
            }
            let side = u(&program["side_count"]);
            let mut init = Vec::new();
            for text in s["init"].as_array().into_iter().flatten() {
                let text = text.as_str().unwrap_or("");
                match crate::instruction(text, side) {
                    Ok(word) => init.push(word),
                    Err(m) => errors.push(error(sm, 0, format!("start-up `{text}`: {m}"))),
                }
            }
            built.push((sm as u8, program, init));
        }
        if !errors.is_empty() {
            return errors;
        }

        self.chip.reset(config["trace"].as_u64().unwrap_or(1 << 20) as u32);
        for g in 0..16 {
            self.chip.set_pad(g, 1, 0, 1, 0);
        }
        for p in config["pads"].as_array().into_iter().flatten() {
            let mode = ["low", "high", "wire", "bus", "clock"].iter().position(|m| p["mode"] == *m).unwrap_or(1);
            let half = p["half"].as_u64().unwrap_or(1) as u32;
            self.chip.set_pad(u(&p["gpio"]), mode as u32, u(&p["source"]), half, u(&p["phase"]));
        }
        self.programs = [None, None, None, None];
        let mut enable = 0u8;
        for (sm, program, init) in built {
            let words: Vec<u32> = program["words"].as_array().into_iter().flatten().map(u).collect();
            let r = &program["registers"];
            let mut host = self.host();
            host.load(1 << sm, &words, u(&program["origin"]) as usize);
            host.write(reg::clkdiv(sm), u(&r["clkdiv"]));
            host.write(reg::execctrl(sm), u(&r["execctrl"]));
            host.write(reg::shiftctrl(sm), u(&r["shiftctrl"]));
            host.write(reg::pinctrl(sm), u(&r["pinctrl"]));
            host.write(reg::codectrl(sm), u(&r["codectrl"]));
            host.write(reg::crcpoly(sm), u(&r["crcpoly"]));
            for word in init {
                host.exec(sm, word);
            }
            enable |= 1 << sm;
            self.programs[sm as usize] = Some(program);
        }
        for t in config["tx"].as_array().into_iter().flatten() {
            let sm = u(&t["sm"]) as u8;
            // Words as numbers, or as text (`0x41 66 'hi'`).
            let words: Vec<u32> = match t["text"].as_str() {
                Some(text) => words::parse(text),
                None => t["words"].as_array().into_iter().flatten().map(u).collect(),
            };
            for w in words {
                self.host().write(reg::txf(sm), w);
            }
        }
        let enable = config["enable"].as_u64().map_or(enable, |e| e as u8);
        self.host().control(enable, 0);
        Vec::new()
    }

    fn side_count(&self, sm: u8) -> u32 {
        self.programs[sm as usize].as_ref().map_or(0, |p| u(&p["side_count"]))
    }

    /// Pushes words into TX FIFO `sm` until it is full.
    pub fn push_tx(&mut self, sm: u8, words: &[u32]) -> Vec<Line> {
        if words.is_empty() {
            return vec![bad("nothing to push: write words like 0x41, 66, 'hi'")];
        }
        let mut n = 0;
        for &w in words {
            if self.host().tx_full(sm) {
                break;
            }
            self.host().write(reg::txf(sm), w);
            n += 1;
        }
        let mut out = Vec::new();
        if n > 0 {
            let pushed: Vec<String> = words[..n].iter().map(|&w| hex(w, 8)).collect();
            out.push(plain(format!("TX{sm} ← {}", pushed.join(" "))));
        }
        if n < words.len() {
            out.push(bad(format!("TX FIFO {sm} full: {} word(s) not pushed", words.len() - n)));
        }
        out
    }

    /// Reads RX FIFO `sm` until it is empty (at most 64 words).
    pub fn read_rx(&mut self, sm: u8) -> Vec<Line> {
        let mut got = Vec::new();
        while got.len() < 64 && !self.host().rx_empty(sm) {
            got.push(self.host().read(reg::rxf(sm)));
        }
        if got.is_empty() {
            return vec![note(format!("RX{sm}: empty"))];
        }
        let ch = |b: u32| if (32..127).contains(&b) { format!("'{}'", char::from(b as u8)) } else { String::new() };
        got.iter()
            .map(|&w| {
                let (lo, hi) = (w & 0xFF, w >> 24);
                plain(format!("RX{sm} → {}   low byte {lo} {}   top byte {hi} {}", hex(w, 8), ch(lo), ch(hi)).trim_end().to_string())
            })
            .collect()
    }

    /// A console command. `breakpoint` stops `run`.
    pub fn console(&mut self, text: &str, breakpoint: Option<(u8, u8)>) -> Answer {
        match self.command(text, breakpoint) {
            Ok(a) => a,
            Err(message) => Answer { lines: vec![bad(message)], ..Answer::default() },
        }
    }

    fn command(&mut self, text: &str, breakpoint: Option<(u8, u8)>) -> Result<Answer, String> {
        let mut parts = text.split_whitespace();
        let cmd = parts.next().unwrap_or("").to_ascii_lowercase();
        let rest: Vec<&str> = parts.collect();
        let sm = || -> Result<u8, String> {
            rest.first().and_then(|t| t.parse::<u8>().ok()).filter(|&n| n < 4).ok_or_else(|| "which state machine? 0 to 3".to_string())
        };
        let after = |n: usize| rest.get(n..).map(|r| r.join(" ")).unwrap_or_default();
        let lines = match cmd.as_str() {
            "" => Vec::new(),
            "help" | "?" => HELP.iter().map(|l| note(*l)).collect(),
            "clear" => return Ok(Answer { clear: true, ..Answer::default() }),
            "tx" => {
                let n = sm()?;
                self.push_tx(n, &words::parse(&after(1)))
            }
            "rx" => self.read_rx(sm()?),
            "exec" => {
                let n = sm()?;
                let instr = after(1);
                let word = crate::instruction(&instr, self.side_count(n))?;
                self.host().exec(n, word);
                vec![plain(format!("EXEC SM{n} {}  {instr}", hex(word, 4)))]
            }
            "read" => {
                let a = address(&after(0)).ok_or("which register? e.g. read id")?;
                let v = self.host().read(a);
                vec![plain(format!("{} → {}  ({v})", hex(a.into(), 2), hex(v, 8)))]
            }
            "write" => {
                let a = rest.first().and_then(|r| address(r));
                let v = words::parse(&after(1)).first().copied();
                let (Some(a), Some(v)) = (a, v) else { return Err("write <register> <value>".into()) };
                self.host().write(a, v);
                vec![plain(format!("{} ← {}", hex(a.into(), 2), hex(v, 8)))]
            }
            "run" => {
                let n = words::parse(&after(0)).first().copied().unwrap_or(1000).max(1);
                let stopped = self.chip.run(n, breakpoint) < n;
                return Ok(Answer { stopped: stopped.then_some(breakpoint).flatten(), ..Answer::default() });
            }
            _ => return Err(format!("unknown command {cmd}: try help")),
        };
        Ok(Answer { lines, ..Answer::default() })
    }
}

/// A register from a name (`fstat`, `clkdiv2`) or a number.
fn address(text: &str) -> Option<u8> {
    let t = text.trim().to_ascii_lowercase();
    reg::by_name(&t).or_else(|| words::number(&t).map(|v| (v & 0x7F) as u8))
}

pub const HELP: [&str; 8] = [
    "tx <sm> <words>       push words into a TX FIFO: tx 0 0x41 66 'hi'",
    "rx <sm>               read an RX FIFO until it is empty",
    "exec <sm> <instr>     run one instruction now: exec 0 set pins, 1",
    "read <reg>            read a register: read id · read fstat · read 0x26",
    "write <reg> <value>   write a register: write ctrl 0x0f",
    "run <cycles>          run the clock: run 10000",
    "clear                 clear this console",
    "registers: ctrl fstat irq padout padin id fdebug txfN rxfN clkdivN execctrlN shiftctrlN pinctrlN pcN codectrlN crcpolyN",
];

/// A console line: `cls` is "", "note" or "bad".
#[derive(serde::Serialize, Debug, PartialEq)]
pub struct Line {
    pub text: String,
    pub cls: &'static str,
}

fn plain(text: impl Into<String>) -> Line {
    Line { text: text.into(), cls: "" }
}
fn note(text: impl Into<String>) -> Line {
    Line { text: text.into(), cls: "note" }
}
fn bad(text: impl Into<String>) -> Line {
    Line { text: text.into(), cls: "bad" }
}

#[derive(serde::Serialize, Default, Debug)]
pub struct Answer {
    pub lines: Vec<Line>,
    pub clear: bool,
    /// The breakpoint, when a `run` stopped on it.
    pub stopped: Option<(u8, u8)>,
}
