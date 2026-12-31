use super::param::{Param, ParamKind};
use crate::coding::{LineCode, WordOrder};
use serde_json::{Value, json};

/// The row of a decoder's setup that names none.
const DEFAULT_ROW: i64 = 8;

/// The types of decoders, or of devices, each with its name and its
/// parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Catalog {
    /// Arrival Usage: in the order of the page's list. Keyed Usage: by type,
    /// among a few.
    entries: Vec<CatalogEntry>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CatalogEntry {
    type_name: &'static str,
    name: &'static str,
    /// A device that answers the chip.
    answers: bool,
    /// Arrival Usage: in the order of the page's form.
    params: Vec<Param>,
}

impl Catalog {
    pub fn of_decoders() -> Self {
        Catalog {
            entries: decoder_entries(),
        }
    }

    /// The devices that send, then those that answer.
    pub fn of_devices() -> Self {
        let mut entries = sender_entries();
        entries.push(eeprom_entry());
        Catalog { entries }
    }

    /// `[{type, name, params}]`, and `answers` for a device that does.
    pub fn to_value(&self) -> Value {
        self.entries.iter().map(CatalogEntry::to_value).collect()
    }

    /// The name of the type of `setup`.
    pub fn name_of(&self, setup: &Value) -> Option<&'static str> {
        self.entry_of(setup).map(|entry| entry.name)
    }

    /// A setup with the defaults for the parameters it leaves out.
    pub fn to_filled(&self, setup: &Value) -> Value {
        let mut filled = setup.clone();
        for param in self
            .entry_of(setup)
            .into_iter()
            .flat_map(|entry| &entry.params)
        {
            if filled[param.key].is_null() {
                filled[param.key] = default_of(param);
            }
        }
        filled
    }
}

impl Catalog {
    fn entry_of(&self, setup: &Value) -> Option<&CatalogEntry> {
        self.entries
            .iter()
            .find(|entry| setup["type"] == entry.type_name)
    }
}

impl CatalogEntry {
    fn new(type_name: &'static str, name: &'static str, params: Vec<Param>) -> Self {
        CatalogEntry {
            type_name,
            name,
            answers: false,
            params,
        }
    }

    fn to_value(&self) -> Value {
        let params: Vec<Value> = self.params.iter().map(Param::to_value).collect();
        match self.answers {
            true => json!({
                "type": self.type_name, "name": self.name, "params": params, "answers": true,
            }),
            false => json!({"type": self.type_name, "name": self.name, "params": params}),
        }
    }
}

fn default_of(param: &Param) -> Value {
    match param.kind {
        ParamKind::Row => json!(DEFAULT_ROW),
        _ => param.to_value()["value"].take(),
    }
}

fn row(key: &'static str, label: &'static str) -> Param {
    Param::new(key, label, ParamKind::Row)
}

fn optional_row(key: &'static str, label: &'static str) -> Param {
    Param::new(key, label, ParamKind::OptionalRow)
}

fn pin(key: &'static str, label: &'static str, gpio: u32) -> Param {
    Param::new(key, label, ParamKind::Pin(gpio))
}

fn number(key: &'static str, label: &'static str, value: u32) -> Param {
    Param::new(key, label, ParamKind::Number(value))
}

fn text(key: &'static str, label: &'static str, value: &'static str) -> Param {
    Param::new(key, label, ParamKind::Text(value))
}

fn choice(key: &'static str, label: &'static str, names: &'static [&'static str]) -> Param {
    Param::new(key, label, ParamKind::Choice(names))
}

fn decoder_entries() -> Vec<CatalogEntry> {
    vec![
        CatalogEntry::new(
            "uart",
            "UART",
            vec![
                row("rx", "line"),
                number("bit", "cycles per bit", 16),
                number("bits", "data bits", 8),
                choice("parity", "parity", &["none", "even", "odd"]),
                choice("invert", "idle", &["high", "low"]),
            ],
        ),
        CatalogEntry::new(
            "spi",
            "SPI",
            vec![
                row("sck", "SCK"),
                row("mosi", "MOSI"),
                optional_row("miso", "MISO"),
                optional_row("cs", "CS (low)"),
                choice("mode", "mode", &["0", "1", "2", "3"]),
                number("bits", "bits", 8),
            ],
        ),
        CatalogEntry::new("i2c", "I2C", vec![row("scl", "SCL"), row("sda", "SDA")]),
        CatalogEntry::new(
            "onewire",
            "1-Wire",
            vec![
                row("line", "bus"),
                number("slot", "0/1 limit (cycles)", 900),
                number("reset", "reset limit (cycles)", 24000),
            ],
        ),
        CatalogEntry::new(
            "ws2812",
            "WS2812",
            vec![
                row("line", "data"),
                number("one", "1 if high over (cycles)", 36),
                number("reset", "reset if low over (cycles)", 600),
            ],
        ),
        CatalogEntry::new(
            "ps2",
            "PS/2",
            vec![row("clock", "clock"), row("data", "data")],
        ),
        // Any protocol that has no decoder of its own: its bits, as words.
        CatalogEntry::new(
            "line",
            "Bits",
            vec![
                row("line", "line"),
                number("bit", "cycles per bit", 16),
                choice("code", "code", &LineCode::NAMES),
                number("bits", "bits per word", 8),
                choice("order", "order", &WordOrder::NAMES),
                choice("idle", "idle", &["low", "high"]),
            ],
        ),
    ]
}

fn sender_entries() -> Vec<CatalogEntry> {
    vec![
        CatalogEntry::new(
            "uart",
            "UART sender",
            vec![
                pin("pin", "pin", 8),
                number("bit", "cycles per bit", 16),
                choice("parity", "parity", &["none", "even", "odd"]),
                text("data", "bytes", "'hello'"),
            ],
        ),
        CatalogEntry::new(
            "ps2",
            "PS/2 keyboard",
            vec![
                pin("data", "DATA pin", 8),
                pin("clock", "CLK pin", 9),
                number("half", "half clock (cycles)", 2400),
                text("bytes", "scan codes", "0x1c, 0xf0, 0x1c"),
            ],
        ),
        CatalogEntry::new(
            "nec",
            "NEC IR remote",
            vec![
                pin("pin", "receiver output", 8),
                number("address", "address", 4),
                number("command", "command", 8),
                number("repeats", "repeat codes", 0),
                number("unit", "cycles per 562.5 µs unit", 33750),
            ],
        ),
        CatalogEntry::new(
            "levels",
            "Levels",
            vec![
                pin("pin", "pin", 8),
                text("runs", "level cycles, ...", "0 100, 1 50, 0 200"),
            ],
        ),
        // Any protocol that has no device of its own: words as bits in a line code.
        CatalogEntry::new(
            "line",
            "Bits",
            vec![
                pin("pin", "pin", 8),
                number("bit", "cycles per bit", 16),
                choice("code", "code", &LineCode::NAMES),
                number("bits", "bits per word", 8),
                choice("order", "order", &WordOrder::NAMES),
                choice("idle", "idle", &["low", "high"]),
                text("data", "words", "0x55 0xd5 'hi'"),
            ],
        ),
    ]
}

fn eeprom_entry() -> CatalogEntry {
    CatalogEntry {
        type_name: "i2c-eeprom",
        name: "I2C EEPROM (24C02)",
        answers: true,
        params: vec![
            pin("sda", "SDA pin", 0),
            pin("scl", "SCL pin", 1),
            number("address", "address (7 bits)", 0x50),
            text("data", "memory from 0", "'ferisc'"),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_setup_gets_the_defaults_it_leaves_out() {
        let filled = Catalog::of_decoders().to_filled(&json!({"type": "spi", "sck": 3}));
        let whole = json!({
            "type": "spi", "sck": 3, "mosi": DEFAULT_ROW, "miso": -1, "cs": -1, "mode": "0",
            "bits": 8,
        });
        assert_eq!(filled, whole);
    }

    #[test]
    fn a_setup_of_an_unknown_type_stays_as_it_is() {
        let setup = json!({"type": "can"});
        let devices = Catalog::of_devices();
        assert_eq!(devices.to_filled(&setup), setup);
        assert_eq!(devices.name_of(&setup), None);
    }
}
