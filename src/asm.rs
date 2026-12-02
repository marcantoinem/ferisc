//! Assembler for the ferisc instruction set (docs/architecture.md).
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

use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub instructions: Vec<u16>,
    pub side_count: u8,
    pub wrap_bottom: u8,
    pub wrap_top: u8,
    pub labels: HashMap<String, u8>,
}

impl Program {
    /// `EXECCTRL` value with this program's wrap settings and the given jmp pin.
    pub fn execctrl(&self, jmp_pin: u8) -> u32 {
        u32::from(self.wrap_bottom) | u32::from(self.wrap_top) << 8 | u32::from(jmp_pin & 15) << 16
    }

    pub fn label(&self, name: &str) -> u8 {
        self.labels[name]
    }
}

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

pub const MEMORY_WORDS: usize = 32;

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
            if labels.insert(name.to_string(), statements.len() as u8).is_some() {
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
        .map(|(line, text)| {
            encode(text, side_count, &labels).map_err(|message| AsmError { line: *line, message })
        })
        .collect::<Result<Vec<_>, _>>()?;

    Ok(Program {
        wrap_bottom: wrap_bottom.unwrap_or(0),
        wrap_top: wrap_top.unwrap_or((instructions.len().max(1) - 1) as u8),
        instructions,
        side_count,
        labels,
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

fn ranged(text: &str, max: u32, what: &str) -> Result<u16, String> {
    let n = parse_number(text)?;
    if n > max {
        return Err(format!("{what} must be at most {max}, got {n}"));
    }
    Ok(n as u16)
}

/// Bit count operand: 1..=32, encoded with 32 as 0.
fn count(text: &str) -> Result<u16, String> {
    let n = parse_number(text)?;
    match n {
        1..=31 => Ok(n as u16),
        32 => Ok(0),
        _ => Err(format!("bit count must be 1 to 32, got {n}")),
    }
}

fn encode(text: &str, side_count: u8, labels: &HashMap<String, u8>) -> Result<u16, String> {
    // Split off `[delay]` and `side n`.
    let mut body = text.to_string();
    let mut delay = 0u16;
    if let Some(open) = body.find('[') {
        let close = body.find(']').ok_or("missing `]`")?;
        delay = parse_number(&body[open + 1..close])? as u16;
        body = format!("{}{}", &body[..open], &body[close + 1..]);
    }
    let mut side = None;
    if let Some(at) = body.find(" side ") {
        side = Some(parse_number(body[at + 6..].trim())? as u16);
        body.truncate(at);
    }
    let delay_bits = 5 - side_count;
    if delay >= 1 << delay_bits {
        return Err(format!("delay {delay} does not fit in {delay_bits} bits"));
    }
    let side_field = match (side, side_count) {
        (None, 0) => 0,
        (Some(_), 0) => return Err("side used without .side_set".into()),
        (None, _) => return Err("every instruction needs `side` when .side_set is set".into()),
        (Some(v), n) => {
            if v >= 1 << n {
                return Err(format!("side value {v} does not fit in {n} bits"));
            }
            v
        }
    };
    let side_delay = side_field << delay_bits | delay;

    let body = body.trim();
    let (mnemonic, rest) = match body.find(char::is_whitespace) {
        Some(at) => (&body[..at], body[at..].trim()),
        None => (body, ""),
    };
    let args: Vec<&str> = if rest.is_empty() {
        Vec::new()
    } else {
        rest.split(',').map(str::trim).collect()
    };
    let address = |name: &str| -> Result<u16, String> {
        match labels.get(name) {
            Some(&a) => Ok(u16::from(a)),
            None => ranged(name, 31, "address").map_err(|_| format!("unknown label `{name}`")),
        }
    };

    let (opcode, operands): (u16, u16) = match mnemonic {
        "nop" => (5, 2 << 5 | 2), // mov y, y
        "jmp" => {
            // Both `jmp x-- loop` and `jmp x--, loop` are accepted.
            let words: Vec<&str> = rest.split([',', ' ', '\t']).filter(|w| !w.is_empty()).collect();
            let (cond, target) = match words.as_slice() {
                [target] => (0, *target),
                [cond, target] => {
                    let cond = match *cond {
                        "!x" => 1,
                        "x--" => 2,
                        "!y" => 3,
                        "y--" => 4,
                        "x!=y" => 5,
                        "pin" => 6,
                        "!osre" => 7,
                        other => return Err(format!("unknown jmp condition `{other}`")),
                    };
                    (cond, *target)
                }
                _ => return Err("jmp takes [condition,] target".into()),
            };
            (0, cond << 5 | address(target)?)
        }
        "wait" => {
            // wait <polarity> <gpio|pin|irq> <index>
            let words: Vec<&str> = rest.split_whitespace().collect();
            let [polarity, source, index] = words.as_slice() else {
                return Err("wait takes polarity, source and index".into());
            };
            let polarity = ranged(polarity, 1, "polarity")?;
            let (source, max) = match *source {
                "gpio" => (0, 15),
                "pin" => (1, 15),
                "irq" => (2, 7),
                other => return Err(format!("unknown wait source `{other}`")),
            };
            (1, polarity << 7 | source << 5 | ranged(index, max, "index")?)
        }
        "in" => {
            let [source, n] = args.as_slice() else {
                return Err("in takes source, bit count".into());
            };
            let source = match *source {
                "pins" => 0,
                "x" => 1,
                "y" => 2,
                "null" => 3,
                "isr" => 6,
                "osr" => 7,
                other => return Err(format!("unknown in source `{other}`")),
            };
            (2, source << 5 | count(n)?)
        }
        "out" => {
            let [destination, n] = args.as_slice() else {
                return Err("out takes destination, bit count".into());
            };
            let destination = match *destination {
                "pins" => 0,
                "x" => 1,
                "y" => 2,
                "null" => 3,
                "pindirs" => 4,
                "pc" => 5,
                "isr" => 6,
                other => return Err(format!("unknown out destination `{other}`")),
            };
            (3, destination << 5 | count(n)?)
        }
        "push" | "pull" => {
            let mut bits = if mnemonic == "pull" { 1 << 7 } else { 0 };
            let mut block = true;
            for word in rest.split_whitespace() {
                match (mnemonic, word) {
                    ("push", "iffull") | ("pull", "ifempty") => bits |= 1 << 6,
                    (_, "block") => block = true,
                    (_, "noblock") => block = false,
                    (_, other) => return Err(format!("unknown {mnemonic} option `{other}`")),
                }
            }
            if block {
                bits |= 1 << 5;
            }
            (4, bits)
        }
        "mov" => {
            let [destination, source] = args.as_slice() else {
                return Err("mov takes destination, source".into());
            };
            let destination = match *destination {
                "pins" => 0,
                "x" => 1,
                "y" => 2,
                "pc" => 5,
                "isr" => 6,
                "osr" => 7,
                other => return Err(format!("unknown mov destination `{other}`")),
            };
            let (operation, source) = if let Some(s) = source.strip_prefix('~').or(source.strip_prefix('!')) {
                (1, s.trim())
            } else if let Some(s) = source.strip_prefix("::") {
                (2, s.trim())
            } else {
                (0, *source)
            };
            let source = match source {
                "pins" => 0,
                "x" => 1,
                "y" => 2,
                "null" => 3,
                "status" => 5,
                "isr" => 6,
                "osr" => 7,
                other => return Err(format!("unknown mov source `{other}`")),
            };
            (5, destination << 5 | operation << 3 | source)
        }
        "irq" => {
            let words: Vec<&str> = rest.split_whitespace().collect();
            match words.as_slice() {
                ["clear", index] => (6, 1 << 6 | ranged(index, 7, "irq index")?),
                ["set", index] | [index] => (6, ranged(index, 7, "irq index")?),
                _ => return Err("irq takes [set|clear] index".into()),
            }
        }
        "set" => {
            let [destination, value] = args.as_slice() else {
                return Err("set takes destination, value".into());
            };
            let destination = match *destination {
                "pins" => 0,
                "x" => 1,
                "y" => 2,
                "pindirs" => 4,
                other => return Err(format!("unknown set destination `{other}`")),
            };
            (7, destination << 5 | ranged(value, 31, "set value")?)
        }
        other => return Err(format!("unknown instruction `{other}`")),
    };
    Ok(opcode << 13 | side_delay << 8 | operands)
}

#[cfg(test)]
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
    fn errors() {
        assert!(assemble("set x, 32").is_err());
        assert!(assemble(".side_set 1\nnop").is_err());
        assert!(assemble("jmp nowhere").is_err());
        assert!(assemble("nop [32]").is_err());
    }
}
