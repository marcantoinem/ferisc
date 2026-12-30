//! Settings as directives.

use crate::config::{Coder, Config, Shift};

/// Writes the settings that differ from the reset values as directives, one
/// a line.
pub struct SettingWriter {
    text: String,
}

impl SettingWriter {
    pub fn new() -> Self {
        SettingWriter {
            text: String::new(),
        }
    }

    pub fn write(mut self, config: &Config) -> String {
        self.write_directive("out_count", number(config.out_count, 0));
        self.write_directive("set_count", number(config.set_count, 0));
        self.write_directive("jmp_irq", config.jmp_irq.map(|flag| flag.to_string()));
        self.write_directive("wait_timeout", config.wait_timeout.then(String::new));
        self.write_directive("shift", shift(config.shift));
        self.write_directive("coder", coder(config.coder));
        self.text
    }
}

impl SettingWriter {
    fn write_directive(&mut self, name: &str, value: Option<String>) {
        let line = value.map(|value| format!(".{name} {value}"));
        self.text
            .extend(line.iter().flat_map(|line| [line.trim_end(), "\n"]));
    }
}

/// `value` where it is not `default`.
fn number(value: u8, default: u8) -> Option<String> {
    (value != default).then(|| value.to_string())
}

/// `name`, or `name=false` for a flag that the default sets.
fn flag(name: &str, value: bool, default: bool) -> Option<String> {
    match (value, default) {
        (true, false) => Some(name.to_string()),
        (false, true) => Some(format!("{name}=false")),
        _ => None,
    }
}

fn named(name: &str, value: Option<String>) -> Option<String> {
    value.map(|value| format!("{name}={value}"))
}

/// The options that are there, on one line; `None` when all are absent.
fn joined<const N: usize>(options: [Option<String>; N]) -> Option<String> {
    let options: Vec<String> = options.into_iter().flatten().collect();
    (!options.is_empty()).then(|| options.join(" "))
}

fn shift(shift: Shift) -> Option<String> {
    let default = Shift::default();
    let push_threshold = number(shift.push_threshold, default.push_threshold);
    let pull_threshold = number(shift.pull_threshold, default.pull_threshold);
    joined([
        flag("autopush", shift.autopush, default.autopush),
        flag("autopull", shift.autopull, default.autopull),
        flag("in_right", shift.in_right, default.in_right),
        flag("out_right", shift.out_right, default.out_right),
        named("push_threshold", push_threshold),
        named("pull_threshold", pull_threshold),
        named("tx_link", shift.tx_link.map(|source| source.to_string())),
    ])
}

fn coder(coder: Coder) -> Option<String> {
    let default = Coder::default();
    let crc_poly = (coder.crc_poly != 0).then(|| format!("{:#06x}", coder.crc_poly));
    let crc_poly32 = (coder.crc_poly32 != 0).then(|| format!("{:#010x}", coder.crc_poly32));
    joined([
        flag("tx", coder.tx, default.tx),
        flag("rx", coder.rx, default.rx),
        flag("nrzi", coder.nrzi, default.nrzi),
        flag("stuff_ones", coder.stuff_ones, default.stuff_ones),
        flag("resync", coder.resync, default.resync),
        flag("manchester", coder.manchester, default.manchester),
        flag("crc32", coder.crc32, default.crc32),
        named("stuff_len", number(coder.stuff_len, default.stuff_len)),
        named("bit_steps", number(coder.bit_steps, default.bit_steps)),
        named("crc_poly", crc_poly),
        named("crc_poly32", crc_poly32),
    ])
}
