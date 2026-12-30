//! The rows of the waveforms.

/// The host's lines, by name.
const HOST_LINES: [(&str, i64); 4] = [("sck", 200), ("cs", 201), ("mosi", 202), ("miso", 203)];

/// The numbered pins: a name is a prefix, a number and a suffix, and its row
/// is the number plus an offset.
const NUMBERED_PINS: [NumberedPins; 10] = [
    NumberedPins {
        prefix: "irq",
        suffix: "",
        first: 0,
        last: 7,
        offset: 300,
    },
    NumberedPins {
        prefix: "gpio",
        suffix: "in",
        first: 8,
        last: 12,
        offset: 100,
    },
    NumberedPins {
        prefix: "gpio",
        suffix: "out",
        first: 0,
        last: 14,
        offset: 0,
    },
    NumberedPins {
        prefix: "gpio",
        suffix: "",
        first: 0,
        last: 14,
        offset: 0,
    },
    NumberedPins {
        prefix: "uio",
        suffix: "",
        first: 0,
        last: 7,
        offset: 0,
    },
    NumberedPins {
        prefix: "uo",
        suffix: "",
        first: 0,
        last: 6,
        offset: 8,
    },
    NumberedPins {
        prefix: "out_",
        suffix: "",
        first: 0,
        last: 6,
        offset: 8,
    },
    NumberedPins {
        prefix: "ui",
        suffix: "",
        first: 3,
        last: 7,
        offset: 105,
    },
    NumberedPins {
        prefix: "out",
        suffix: "",
        first: 0,
        last: 14,
        offset: 0,
    },
    NumberedPins {
        prefix: "in",
        suffix: "",
        first: 8,
        last: 12,
        offset: 100,
    },
];

struct NumberedPins {
    prefix: &'static str,
    suffix: &'static str,
    first: i64,
    last: i64,
    offset: i64,
}

/// A one-bit row of the trace, by its id (as app/lib/signals.js): 0 to 14
/// the GPIO driven by the chip, 100 + n the inputs 8 to 12, 200 to 203 the
/// host's SCK, CS, MOSI and MISO, 300 + n the IRQ flags; below 0, no row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Row(i64);

impl Row {
    pub fn from_id(id: i64) -> Self {
        Row(id)
    }

    /// A row by the name of its pin, in lower case: `gpio8`, `gpio8out`,
    /// `out8` or `uo0` for what the chip drives, `gpio8in`, `in8` or `ui3`
    /// for what it reads, `sck`, `irq0`.
    pub fn from_name(name: &str) -> Option<Self> {
        let name = name.strip_prefix("host").unwrap_or(name);
        let host_line = HOST_LINES
            .iter()
            .find(|(line, _)| *line == name)
            .map(|&(_, id)| id);
        host_line
            .or_else(|| NUMBERED_PINS.iter().find_map(|pins| pins.row_id(name)))
            .map(Row)
    }

    pub fn is_present(self) -> bool {
        self.0 >= 0
    }

    /// The bit of the row in the first trace word of a cycle (see
    /// web/sim/sim.cpp); `None` when the trace has no such row.
    pub fn to_trace_bit(self) -> Option<u32> {
        match self.0 {
            0..=14 => Some(self.0 as u32),
            108..=112 => Some(self.0 as u32 - 100 + 7),
            200..=203 => Some(self.0 as u32 - 200 + 20),
            300..=307 => Some(self.0 as u32 - 300 + 24),
            _ => None,
        }
    }
}

impl NumberedPins {
    fn row_id(&self, name: &str) -> Option<i64> {
        let digits = name.strip_prefix(self.prefix)?.strip_suffix(self.suffix)?;
        let number: i64 = digits.parse().ok()?;
        (self.first..=self.last)
            .contains(&number)
            .then_some(number + self.offset)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_has_its_bit_of_the_trace_word() {
        let cases = [
            (8, Some(8)),
            (110, Some(17)),
            (203, Some(23)),
            (307, Some(31)),
            (400, None),
        ];
        for (id, bit) in cases {
            assert_eq!(Row(id).to_trace_bit(), bit, "row {id}");
        }
    }

    #[test]
    fn every_name_of_a_pin_gives_its_row() {
        let cases = [
            ("gpio8", 8),
            ("gpio8out", 8),
            ("gpio8in", 108),
            ("uio3", 3),
            ("uo0", 8),
            ("out_1", 9),
            ("out9", 9),
            ("ui3", 108),
            ("in12", 112),
            ("hostsck", 200),
            ("miso", 203),
            ("irq7", 307),
        ];
        for (name, id) in cases {
            assert_eq!(Row::from_name(name), Some(Row(id)), "{name}");
        }
    }

    #[test]
    fn a_name_out_of_range_is_no_pin() {
        for name in ["gpio15", "gpio7in", "irq8", "uo7", "ui2", "out", "scl", "8"] {
            assert_eq!(Row::from_name(name), None, "{name}");
        }
    }
}
