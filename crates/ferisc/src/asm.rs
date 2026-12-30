//! Text assembler for the ferisc instruction set (docs/isa.md).
//!
//! Programs written in Rust with [`crate::program`] do not need it; it stays
//! for listings ([`Program`] prints as assembler) and for tools that take text.
//!
//! Syntax, one statement per line, `;` or `//` starts a comment:
//!
//! ```text
//! .side_set 1          ; side-set bits used by this program (0 to 5)
//! .wrap_target         ; next instruction is wrap_bottom
//! label:
//!     set pindirs, 1
//!     out pins, 1   side 0 [3]
//!     jmp x-- label
//! .wrap                ; previous instruction is wrap_top
//! ```
//!
//! The other program options of `#[program(...)]` are directives too, with
//! the same names; flags are bare names, `name=false` clears one, and
//! `.shift` and `.coder` start from the reset value like `shift(..)` and
//! `coder(..)`:
//!
//! ```text
//! .out_count 1
//! .set_count 2
//! .jmp_irq 3
//! .wait_timeout
//! .shift autopull pull_threshold=8 tx_link=1
//! .coder tx rx nrzi stuff_len=6 bit_steps=4 crc_poly=0x8005
//! ; or, for a CRC of up to 32 bits (here CRC-32C):
//! .coder rx crc32 crc_poly32=0x1edc6f41
//! ```
//!
//! [`listing`] prints a program with these directives, so that its text
//! assembles to the same program and settings.

use crate::Program;
use crate::config::{Coder, Config, Shift};
use crate::isa::{
    Cond, InSource, Instr, MovDest, MovOp, MovSource, Op, OutDest, SetDest, WaitSource,
};
pub use crate::isa::{MEMORY_WORDS, PAGE_WORDS};
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AsmError {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for AsmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for AsmError {}

/// Assembles a program. Labels may be used before they are defined.
pub fn assemble(source: &str) -> Result<Program, AsmError> {
    let mut side_count = 0u8;
    let mut labels = HashMap::new();
    let mut statements = Vec::new();
    let mut wrap_bottom = None;
    let mut wrap_top = None;
    let mut config = Config::default();

    for (index, raw) in source.lines().enumerate() {
        let line = index + 1;
        let err = |message: String| AsmError { line, message };
        let mut text = raw;
        for marker in [";", "//"] {
            if let Some(at) = text.find(marker) {
                text = &text[..at];
            }
        }
        let mut text = text.trim();
        while let Some(colon) = text.find(':') {
            let name = text[..colon].trim();
            if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
                break;
            }
            if labels
                .insert(name.to_string(), statements.len() as u8)
                .is_some()
            {
                return Err(err(format!("label `{name}` defined twice")));
            }
            text = text[colon + 1..].trim();
        }
        if text.is_empty() {
            continue;
        }
        if let Some(directive) = text.strip_prefix('.') {
            let mut words = directive.split_whitespace();
            match words.next() {
                Some("side_set") => {
                    let n = parse_number(words.next().unwrap_or("")).map_err(err)?;
                    if n > 5 {
                        return Err(err("side_set takes 0 to 5 bits".into()));
                    }
                    side_count = n as u8;
                }
                Some("wrap_target") => wrap_bottom = Some(statements.len() as u8),
                Some("wrap") => {
                    if statements.is_empty() {
                        return Err(err(".wrap before any instruction".into()));
                    }
                    wrap_top = Some(statements.len() as u8 - 1);
                }
                Some(name) => {
                    let rest: Vec<&str> = words.collect();
                    config_directive(&mut config, name, &rest).map_err(err)?;
                }
                None => return Err(err("empty directive".into())),
            }
            continue;
        }
        statements.push((line, text.to_string()));
    }

    if statements.len() > MEMORY_WORDS {
        return Err(AsmError {
            line: statements[MEMORY_WORDS].0,
            message: format!("program longer than {MEMORY_WORDS} instructions"),
        });
    }

    let instructions = statements
        .iter()
        .enumerate()
        .map(|(here, (line, text))| {
            encode(text, here, side_count, &labels).map_err(|message| AsmError {
                line: *line,
                message,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;

    Ok(Program {
        wrap_bottom: wrap_bottom.unwrap_or(0),
        wrap_top: wrap_top.unwrap_or((instructions.len().max(1) - 1) as u8),
        instructions,
        side_count,
        labels,
        origin: 0,
        config,
    })
}

/// The listing of a program with the directives of its settings, at
/// address 0: [`assemble`] gives the same program and [`Config`] back.
pub fn listing(program: &Program) -> String {
    let mut text = String::new();
    let config = &program.config;
    let defaults = Config::default();
    if config.out_count != 0 {
        text += &format!(".out_count {}\n", config.out_count);
    }
    if config.set_count != 0 {
        text += &format!(".set_count {}\n", config.set_count);
    }
    if let Some(flag) = config.jmp_irq {
        text += &format!(".jmp_irq {flag}\n");
    }
    if config.wait_timeout {
        text += ".wait_timeout\n";
    }
    if config.shift != defaults.shift {
        let s = config.shift;
        let d = Shift::default();
        let mut fields = Vec::new();
        for (name, value, default) in [
            ("autopush", s.autopush, d.autopush),
            ("autopull", s.autopull, d.autopull),
            ("in_right", s.in_right, d.in_right),
            ("out_right", s.out_right, d.out_right),
        ] {
            if value != default {
                fields.push(if value { name.to_string() } else { format!("{name}=false") });
            }
        }
        if s.push_threshold != d.push_threshold {
            fields.push(format!("push_threshold={}", s.push_threshold));
        }
        if s.pull_threshold != d.pull_threshold {
            fields.push(format!("pull_threshold={}", s.pull_threshold));
        }
        if let Some(source) = s.tx_link {
            fields.push(format!("tx_link={source}"));
        }
        text += &format!(".shift {}\n", fields.join(" "));
    }
    if config.coder != defaults.coder {
        let c = config.coder;
        let mut fields = Vec::new();
        for (name, value) in [
            ("tx", c.tx),
            ("rx", c.rx),
            ("nrzi", c.nrzi),
            ("stuff_ones", c.stuff_ones),
            ("resync", c.resync),
            ("manchester", c.manchester),
            ("crc32", c.crc32),
        ] {
            if value {
                fields.push(name.to_string());
            }
        }
        if c.stuff_len != 0 {
            fields.push(format!("stuff_len={}", c.stuff_len));
        }
        if c.bit_steps != 0 {
            fields.push(format!("bit_steps={}", c.bit_steps));
        }
        if c.crc_poly != 0 {
            fields.push(format!("crc_poly={:#06x}", c.crc_poly));
        }
        if c.crc_poly32 != 0 {
            fields.push(format!("crc_poly32={:#010x}", c.crc_poly32));
        }
        text += &format!(".coder {}\n", fields.join(" "));
    }
    text + &program.to_string()
}

/// A settings directive: `name` and the words after it.
fn config_directive(config: &mut Config, name: &str, words: &[&str]) -> Result<(), String> {
    let one = || -> Result<&str, String> {
        match words {
            [value] => Ok(*value),
            _ => Err(format!(".{name} takes one value")),
        }
    };
    match name {
        "out_count" => config.out_count = ranged(one()?, 16, "out_count")?,
        "set_count" => config.set_count = ranged(one()?, 5, "set_count")?,
        "jmp_irq" => config.jmp_irq = Some(ranged(one()?, 7, "jmp_irq")?),
        "wait_timeout" => {
            config.wait_timeout = match words {
                [] => true,
                [value] => flag(value)?,
                _ => return Err(".wait_timeout takes at most one value".into()),
            }
        }
        "shift" => {
            let mut shift = Shift::default();
            for (field, value) in fields(words) {
                match field {
                    "autopush" => shift.autopush = flag_or_true(value)?,
                    "autopull" => shift.autopull = flag_or_true(value)?,
                    "in_right" => shift.in_right = flag_or_true(value)?,
                    "out_right" => shift.out_right = flag_or_true(value)?,
                    "push_threshold" => {
                        shift.push_threshold = threshold(needs(field, value)?)?;
                    }
                    "pull_threshold" => {
                        shift.pull_threshold = threshold(needs(field, value)?)?;
                    }
                    "tx_link" => shift.tx_link = Some(ranged(needs(field, value)?, 3, "tx_link")?),
                    other => return Err(format!("unknown shift field `{other}`")),
                }
            }
            config.shift = shift;
        }
        "coder" => {
            let mut coder = Coder::default();
            for (field, value) in fields(words) {
                match field {
                    "tx" => coder.tx = flag_or_true(value)?,
                    "rx" => coder.rx = flag_or_true(value)?,
                    "nrzi" => coder.nrzi = flag_or_true(value)?,
                    "stuff_ones" => coder.stuff_ones = flag_or_true(value)?,
                    "resync" => coder.resync = flag_or_true(value)?,
                    "manchester" => coder.manchester = flag_or_true(value)?,
                    "crc32" => coder.crc32 = flag_or_true(value)?,
                    "stuff_len" => coder.stuff_len = ranged(needs(field, value)?, 7, "stuff_len")?,
                    "bit_steps" => {
                        let n = ranged(needs(field, value)?, 32, "bit_steps")?;
                        if n == 0 {
                            return Err("bit_steps must be 1 to 32".into());
                        }
                        coder.bit_steps = n;
                    }
                    "crc_poly" => {
                        let n = parse_number(needs(field, value)?)?;
                        coder.crc_poly =
                            u16::try_from(n).map_err(|_| format!("crc_poly must fit 16 bits, got {n:#x}"))?;
                    }
                    "crc_poly32" => coder.crc_poly32 = parse_number(needs(field, value)?)?,
                    other => return Err(format!("unknown coder field `{other}`")),
                }
            }
            config.coder = coder;
        }
        other => return Err(format!("unknown directive `.{other}`")),
    }
    Ok(())
}

/// `name` or `name=value` words.
fn fields<'a>(words: &[&'a str]) -> Vec<(&'a str, Option<&'a str>)> {
    words
        .iter()
        .map(|word| match word.split_once('=') {
            Some((name, value)) => (name.trim(), Some(value.trim())),
            None => (word.trim(), None),
        })
        .collect()
}

fn needs<'a>(field: &str, value: Option<&'a str>) -> Result<&'a str, String> {
    value.ok_or_else(|| format!("`{field}` takes a value: `{field}=n`"))
}

fn flag(text: &str) -> Result<bool, String> {
    match text {
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        other => Err(format!("expected true or false, got `{other}`")),
    }
}

fn flag_or_true(value: Option<&str>) -> Result<bool, String> {
    value.map_or(Ok(true), flag)
}

fn threshold(text: &str) -> Result<u8, String> {
    let n = parse_number(text)?;
    if !(1..=32).contains(&n) {
        return Err(format!("threshold must be 1 to 32, got {n}"));
    }
    Ok(n as u8)
}

fn parse_number(text: &str) -> Result<u32, String> {
    let t = text.trim();
    let parsed = if let Some(hex) = t.strip_prefix("0x") {
        u32::from_str_radix(hex, 16)
    } else if let Some(bin) = t.strip_prefix("0b") {
        u32::from_str_radix(bin, 2)
    } else {
        t.parse()
    };
    parsed.map_err(|_| format!("expected a number, got `{t}`"))
}

fn ranged(text: &str, max: u32, what: &str) -> Result<u8, String> {
    let n = parse_number(text)?;
    if n > max {
        return Err(format!("{what} must be at most {max}, got {n}"));
    }
    Ok(n as u8)
}

fn encode(
    text: &str,
    here: usize,
    side_count: u8,
    labels: &HashMap<String, u8>,
) -> Result<u16, String> {
    // Split off `[delay]` and `side n`.
    let mut body = text.to_string();
    let mut delay = 0u8;
    if let Some(open) = body.find('[') {
        let close = body.find(']').ok_or("missing `]`")?;
        delay = ranged(&body[open + 1..close], 31, "delay")?;
        body = format!("{}{}", &body[..open], &body[close + 1..]);
    }
    let mut side = None;
    if let Some(at) = body.find(" side ") {
        side = Some(ranged(body[at + 6..].trim(), 31, "side value")?);
        body.truncate(at);
    }
    let op = parse_op(body.trim(), here, labels)?;
    Instr { op, side, delay }.encode(side_count)
}

fn parse_op(body: &str, here: usize, labels: &HashMap<String, u8>) -> Result<Op, String> {
    let (mnemonic, rest) = match body.find(char::is_whitespace) {
        Some(at) => (&body[..at], body[at..].trim()),
        None => (body, ""),
    };
    let args: Vec<&str> = if rest.is_empty() {
        Vec::new()
    } else {
        rest.split(',').map(str::trim).collect()
    };
    // `jmp` keeps the page of the instruction and encodes the low 5 bits.
    let address = |name: &str| -> Result<u8, String> {
        let target = match labels.get(name) {
            Some(&a) => a,
            None => ranged(name, 255, "address").map_err(|_| format!("unknown label `{name}`"))?,
        };
        if usize::from(target) / PAGE_WORDS != here / PAGE_WORDS {
            return Err(format!(
                "jmp to {name} ({target}) leaves the 32-word page of this instruction ({here}); use `mov pc` or `out pc`"
            ));
        }
        Ok(target % PAGE_WORDS as u8)
    };
    let count = |text: &str| ranged(text, 32, "bit count");

    Ok(match mnemonic {
        "nop" => Op::NOP,
        "jmp" => {
            // Both `jmp x-- loop` and `jmp x--, loop` are accepted.
            let words: Vec<&str> = rest
                .split([',', ' ', '\t'])
                .filter(|w| !w.is_empty())
                .collect();
            match words.as_slice() {
                [target] => Op::Jmp {
                    cond: Cond::Always,
                    target: address(target)?,
                },
                [cond, target] => {
                    let cond = Cond::from_name(cond)
                        .filter(|&c| c != Cond::Always)
                        .ok_or_else(|| format!("unknown jmp condition `{cond}`"))?;
                    Op::Jmp {
                        cond,
                        target: address(target)?,
                    }
                }
                _ => return Err("jmp takes [condition,] target".into()),
            }
        }
        "wait" => {
            // wait <polarity> <gpio|pin|irq> <index>, or wait 1 time 0
            let words: Vec<&str> = rest.split_whitespace().collect();
            let [polarity, source, index] = words.as_slice() else {
                return Err("wait takes polarity, source and index".into());
            };
            let polarity = ranged(polarity, 1, "polarity")? == 1;
            let source = WaitSource::from_name(source)
                .ok_or_else(|| format!("unknown wait source `{source}`"))?;
            Op::Wait {
                polarity,
                source,
                index: ranged(index, 31, "index")?,
            }
        }
        "in" => {
            let [source, n] = args.as_slice() else {
                return Err("in takes source, bit count".into());
            };
            let source = InSource::from_name(source)
                .ok_or_else(|| format!("unknown in source `{source}`"))?;
            Op::In {
                source,
                count: count(n)?,
            }
        }
        "out" => {
            let [dest, n] = args.as_slice() else {
                return Err("out takes destination, bit count".into());
            };
            let dest = OutDest::from_name(dest)
                .ok_or_else(|| format!("unknown out destination `{dest}`"))?;
            Op::Out {
                dest,
                count: count(n)?,
            }
        }
        "push" | "pull" => {
            let mut conditional = false;
            let mut block = true;
            for word in rest.split_whitespace() {
                match (mnemonic, word) {
                    ("push", "iffull") | ("pull", "ifempty") => conditional = true,
                    (_, "block") => block = true,
                    (_, "noblock") => block = false,
                    (_, other) => return Err(format!("unknown {mnemonic} option `{other}`")),
                }
            }
            if mnemonic == "push" {
                Op::Push {
                    if_full: conditional,
                    block,
                }
            } else {
                Op::Pull {
                    if_empty: conditional,
                    block,
                }
            }
        }
        "mov" => {
            let [dest, source] = args.as_slice() else {
                return Err("mov takes destination, source".into());
            };
            let dest = MovDest::from_name(dest)
                .ok_or_else(|| format!("unknown mov destination `{dest}`"))?;
            let (op, source) =
                if let Some(s) = source.strip_prefix('~').or(source.strip_prefix('!')) {
                    (MovOp::Invert, s.trim())
                } else if let Some(s) = source.strip_prefix("::") {
                    (MovOp::Reverse, s.trim())
                } else {
                    (MovOp::None, *source)
                };
            let source = MovSource::from_name(source)
                .ok_or_else(|| format!("unknown mov source `{source}`"))?;
            Op::Mov { dest, op, source }
        }
        "irq" => {
            let words: Vec<&str> = rest.split_whitespace().collect();
            match words.as_slice() {
                ["clear", index] => Op::Irq {
                    clear: true,
                    index: ranged(index, 7, "irq index")?,
                },
                ["set", index] | [index] => Op::Irq {
                    clear: false,
                    index: ranged(index, 7, "irq index")?,
                },
                _ => return Err("irq takes [set|clear] index".into()),
            }
        }
        "set" => {
            let [dest, value] = args.as_slice() else {
                return Err("set takes destination, value".into());
            };
            let dest = SetDest::from_name(dest)
                .ok_or_else(|| format!("unknown set destination `{dest}`"))?;
            Op::Set {
                dest,
                value: ranged(value, 31, "set value")?,
            }
        }
        other => return Err(format!("unknown instruction `{other}`")),
    })
}

#[cfg(test)]
// Instruction words are grouped by field: opcode, delay/side-set, operands.
#[allow(clippy::unusual_byte_groupings)]
mod tests {
    use super::*;

    fn one(text: &str) -> u16 {
        assemble(text).unwrap().instructions[0]
    }

    #[test]
    fn encodings() {
        assert_eq!(one("jmp 3"), 0x0003);
        assert_eq!(one("jmp x-- 5"), 0b000_00000_010_00101);
        assert_eq!(one("wait 1 pin 2"), 0b001_00000_1_01_00010);
        assert_eq!(one("wait 1 time 0"), 0b001_00000_1_11_00000);
        assert_eq!(one("mov y, time"), 0b101_00000_010_11_011);
        assert_eq!(one("in pins, 8"), 0b010_00000_000_01000);
        assert_eq!(one("out x, 32"), 0b011_00000_001_00000);
        assert_eq!(one("pull"), 0b100_00000_1010_0000);
        assert_eq!(one("push iffull noblock"), 0b100_00000_0100_0000);
        assert_eq!(one("mov x, ~osr"), 0b101_00000_001_01_111);
        assert_eq!(one("mov crc, ~null"), 0b101_00000_011_01_011);
        assert_eq!(one("mov osr, crc"), 0b101_00000_111_00_100);
        assert_eq!(one("irq clear 3"), 0b110_00000_0100_0011);
        assert_eq!(one("set pindirs, 1 [7]"), 0b111_00111_100_00001);
        assert_eq!(one(".side_set 2\nnop side 3 [1]"), 0b101_11001_010_00_010);
    }

    #[test]
    fn labels_and_wrap() {
        let p = assemble("start: nop\n.wrap_target\nloop:\n  jmp loop\n.wrap\njmp start").unwrap();
        assert_eq!(p.instructions, vec![0xA042, 0x0001, 0x0000]);
        assert_eq!((p.wrap_bottom, p.wrap_top), (1, 1));
    }

    #[test]
    fn jumps_stay_in_their_page() {
        let mut src = String::from("start: jmp far\n");
        for _ in 1..40 {
            src.push_str("nop\n");
        }
        src.push_str("far: jmp x-- far\nback: jmp start\n");
        // `jmp far` at 0 targets 40: another page.
        assert!(assemble(&src).is_err());
        let src = src
            .replacen("start: jmp far", "start: nop", 1)
            .replace("back: jmp start", "back: jmp far");
        let p = assemble(&src).unwrap();
        assert_eq!(p.label("far"), 40);
        assert_eq!(p.instructions[40], 0b000_00000_010_01000, "page offset 8");
        assert_eq!(p.instructions[41], 0b000_00000_000_01000);
        assert!(assemble(&"nop\n".repeat(257)).is_err());
    }

    #[test]
    fn settings_directives() {
        let p = assemble(
            ".out_count 2\n.set_count 1\n.jmp_irq 3\n.wait_timeout\n\
             .shift autopull out_right=false pull_threshold=8 tx_link=1\n\
             .coder tx rx nrzi stuff_len=6 bit_steps=4 crc_poly=0x8005\nnop",
        )
        .unwrap();
        let c = p.config;
        assert_eq!((c.out_count, c.set_count, c.jmp_irq, c.wait_timeout), (2, 1, Some(3), true));
        assert!(c.shift.autopull && !c.shift.out_right && c.shift.in_right);
        assert_eq!((c.shift.pull_threshold, c.shift.push_threshold, c.shift.tx_link), (8, 32, Some(1)));
        assert!(c.coder.tx && c.coder.rx && c.coder.nrzi && !c.coder.manchester);
        assert_eq!((c.coder.stuff_len, c.coder.bit_steps, c.coder.crc_poly), (6, 4, 0x8005));
        let p = assemble(".coder rx crc32 crc_poly32=0x1edc6f41\nnop").unwrap();
        assert!(p.config.coder.crc32);
        assert_eq!(p.config.coder.crc_poly32, 0x1EDC_6F41);
        assert!(assemble(".shift sideways\nnop").is_err());
        assert!(assemble(".coder bit_steps=0\nnop").is_err());
    }

    #[test]
    fn listings_assemble_back() {
        use crate::programs::*;
        for program in [
            uart::tx(8),
            uart::rx(8, 0),
            spi::master(2, 2, 8),
            can::rx(1),
            ethernet::tx(),
            ethernet::rx(1, 0),
            i2c::controller(2),
            i2c::target(0x42, 0),
            ws2812::tx(3, 4, 3),
            ps2::rx(),
            quadrature::counter(),
            usb::half_duplex(10, 3, 2),
            mil1553::rx(10),
        ] {
            let text = listing(&program);
            let back = assemble(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
            assert_eq!(back.instructions, program.instructions, "{text}");
            assert_eq!(back.config, program.config, "{text}");
            assert_eq!(back.side_count, program.side_count, "{text}");
            assert_eq!((back.wrap_bottom, back.wrap_top), (program.wrap_bottom, program.wrap_top), "{text}");
        }
    }

    #[test]
    fn errors() {
        assert!(assemble("set x, 32").is_err());
        assert!(assemble(".side_set 1\nnop").is_err());
        assert!(assemble("jmp nowhere").is_err());
        assert!(assemble("nop [32]").is_err());
    }
}
