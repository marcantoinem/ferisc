use super::AsmError;
use super::instr_parser::InstrParser;
use super::number::Number;
use super::setting_reader::SettingReader;
use crate::Program;
use crate::isa::MEMORY_WORDS;
use std::collections::HashMap;

/// The pins that a program can side-set.
const MAX_SIDE_COUNT: u8 = 5;

/// An instruction to encode once every label is known.
struct Statement {
    line: usize,
    text: String,
}

/// Assembles a text: reads its lines, then encodes its instructions.
pub struct Assembler {
    side_count: u8,
    /// Keyed Usage: the address of each label.
    labels: HashMap<String, u8>,
    /// Position Usage: by address.
    statements: Vec<Statement>,
    wrap_bottom: Option<u8>,
    wrap_top: Option<u8>,
    settings: SettingReader,
}

impl Assembler {
    pub fn new() -> Self {
        Assembler {
            side_count: 0,
            labels: HashMap::new(),
            statements: Vec::new(),
            wrap_bottom: None,
            wrap_top: None,
            settings: SettingReader::default(),
        }
    }

    pub fn assemble(mut self, source: &str) -> Result<Program, AsmError> {
        for (line, text) in (1..).zip(source.lines()) {
            self.read_line(line, text)
                .map_err(|message| AsmError { line, message })?;
        }
        if let Some(beyond) = self.statements.get(MEMORY_WORDS) {
            return Err(AsmError {
                line: beyond.line,
                message: format!("program longer than {MEMORY_WORDS} instructions"),
            });
        }
        let instructions = self.encode()?;
        let last = instructions.len().max(1) - 1;
        Ok(Program {
            instructions,
            side_count: self.side_count,
            wrap_bottom: self.wrap_bottom.unwrap_or(0),
            wrap_top: self.wrap_top.unwrap_or(last as u8),
            labels: self.labels,
            origin: 0,
            config: self.settings.config(),
        })
    }
}

impl Assembler {
    fn read_line(&mut self, line: usize, text: &str) -> Result<(), String> {
        let text = self.read_labels(without_comment(text).trim())?;
        if text.is_empty() {
            return Ok(());
        }
        if let Some(directive) = text.strip_prefix('.') {
            return self.read_directive(directive);
        }
        self.statements.push(Statement {
            line,
            text: text.to_string(),
        });
        Ok(())
    }

    /// Reads the labels that `text` starts with. Returns what follows them.
    fn read_labels<'a>(&mut self, mut text: &'a str) -> Result<&'a str, String> {
        while let Some((name, rest)) = split_label(text) {
            let address = self.statements.len() as u8;
            if self.labels.insert(name.to_string(), address).is_some() {
                return Err(format!("label `{name}` defined twice"));
            }
            text = rest;
        }
        Ok(text)
    }

    fn read_directive(&mut self, directive: &str) -> Result<(), String> {
        let words: Vec<&str> = directive.split_whitespace().collect();
        let next = self.statements.len() as u8;
        match words.as_slice() {
            [] => return Err("empty directive".into()),
            ["side_set", rest @ ..] => self.side_count = side_count(rest)?,
            ["wrap_target", ..] => self.wrap_bottom = Some(next),
            ["wrap", ..] if self.statements.is_empty() => {
                return Err(".wrap before any instruction".into());
            }
            ["wrap", ..] => self.wrap_top = Some(next.wrapping_sub(1)),
            [name, rest @ ..] => self.settings.read(name, rest)?,
        }
        Ok(())
    }

    fn encode(&self) -> Result<Vec<u16>, AsmError> {
        let parser = InstrParser::new(&self.labels);
        self.statements
            .iter()
            .enumerate()
            .map(|(address, statement)| {
                parser
                    .parse(&statement.text, address)
                    .and_then(|instr| instr.to_word(self.side_count))
                    .map_err(|message| AsmError {
                        line: statement.line,
                        message,
                    })
            })
            .collect()
    }
}

fn without_comment(text: &str) -> &str {
    let text = text.split_once(';').map_or(text, |(code, _)| code);
    text.split_once("//").map_or(text, |(code, _)| code)
}

/// `name: rest`.
fn split_label(text: &str) -> Option<(&str, &str)> {
    let (name, rest) = text.split_once(':')?;
    let name = name.trim();
    let named = !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_');
    named.then_some((name, rest.trim()))
}

fn side_count(words: &[&str]) -> Result<u8, String> {
    let count = Number::from_text(words.first().unwrap_or(&""))?;
    count
        .at_most(MAX_SIDE_COUNT, "side_set")
        .map_err(|_| "side_set takes 0 to 5 bits".into())
}
