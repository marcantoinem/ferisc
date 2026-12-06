//! Text assembler for the ferisc instruction set (docs/architecture.md).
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

use crate::Program;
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
                other => return Err(err(format!("unknown directive {other:?}"))),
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
        config: Default::default(),
    })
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
            // wait <polarity> <gpio|pin|irq> <index>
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
    fn errors() {
        assert!(assemble("set x, 32").is_err());
        assert!(assemble(".side_set 1\nnop").is_err());
        assert!(assemble("jmp nowhere").is_err());
        assert!(assemble("nop [32]").is_err());
    }
}
