//! The directives of the state machine settings.

use super::option::DirectiveOption;
use crate::config::{Coder, Config, Shift};

/// Reads settings directives into a [`Config`].
#[derive(Default)]
pub struct SettingReader {
    config: Config,
}

impl SettingReader {
    /// Reads the directive `name`, `words` being what follows it.
    pub fn read(&mut self, name: &str, words: &[&str]) -> Result<(), String> {
        match name {
            "out_count" => self.config.out_count = only(name, words)?.at_most(16)?,
            "set_count" => self.config.set_count = only(name, words)?.at_most(5)?,
            "jmp_irq" => self.config.jmp_irq = Some(only(name, words)?.at_most(7)?),
            "wait_timeout" => self.config.wait_timeout = only_flag(name, words)?,
            "shift" => self.config.shift = shift(words)?,
            "coder" => self.config.coder = coder(words)?,
            other => return Err(format!("unknown directive `.{other}`")),
        }
        Ok(())
    }

    pub fn config(&self) -> Config {
        self.config
    }
}

/// The value of a directive that takes one.
fn only<'a>(name: &'a str, words: &[&'a str]) -> Result<DirectiveOption<'a>, String> {
    match words {
        [value] => Ok(DirectiveOption {
            name,
            value: Some(value),
        }),
        _ => Err(format!(".{name} takes one value")),
    }
}

fn only_flag(name: &str, words: &[&str]) -> Result<bool, String> {
    let value = match words {
        [] => None,
        [value] => Some(*value),
        _ => return Err(format!(".{name} takes at most one value")),
    };
    DirectiveOption { name, value }.to_flag()
}

fn shift(words: &[&str]) -> Result<Shift, String> {
    let mut shift = Shift::default();
    for option in words.iter().map(|word| DirectiveOption::from_word(word)) {
        match option.name {
            "autopush" => shift.autopush = option.to_flag()?,
            "autopull" => shift.autopull = option.to_flag()?,
            "in_right" => shift.in_right = option.to_flag()?,
            "out_right" => shift.out_right = option.to_flag()?,
            "push_threshold" => shift.push_threshold = bit_count(option, "threshold")?,
            "pull_threshold" => shift.pull_threshold = bit_count(option, "threshold")?,
            "tx_link" => shift.tx_link = Some(option.at_most(3)?),
            other => return Err(format!("unknown shift field `{other}`")),
        }
    }
    Ok(shift)
}

fn coder(words: &[&str]) -> Result<Coder, String> {
    let mut coder = Coder::default();
    for option in words.iter().map(|word| DirectiveOption::from_word(word)) {
        match option.name {
            "tx" => coder.tx = option.to_flag()?,
            "rx" => coder.rx = option.to_flag()?,
            "nrzi" => coder.nrzi = option.to_flag()?,
            "stuff_ones" => coder.stuff_ones = option.to_flag()?,
            "resync" => coder.resync = option.to_flag()?,
            "manchester" => coder.manchester = option.to_flag()?,
            "crc32" => coder.crc32 = option.to_flag()?,
            "stuff_len" => coder.stuff_len = option.at_most(7)?,
            "bit_steps" => coder.bit_steps = bit_count(option, "bit_steps")?,
            "crc_poly" => coder.crc_poly = crc_poly(option)?,
            "crc_poly32" => coder.crc_poly32 = option.to_number()?.as_u32(),
            other => return Err(format!("unknown coder field `{other}`")),
        }
    }
    Ok(coder)
}

/// A value of 1 to 32, called `what` in the message.
fn bit_count(option: DirectiveOption, what: &str) -> Result<u8, String> {
    let count = option.to_number()?.as_u32();
    u8::try_from(count)
        .ok()
        .filter(|count| (1..=32).contains(count))
        .ok_or_else(|| format!("{what} must be 1 to 32, got {count}"))
}

fn crc_poly(option: DirectiveOption) -> Result<u16, String> {
    let poly = option.to_number()?.as_u32();
    u16::try_from(poly).map_err(|_| format!("crc_poly must fit 16 bits, got {poly:#x}"))
}
