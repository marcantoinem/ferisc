//! What an input pad reads.

/// What a pad reads when the chip does not drive it (`PadMode` in
/// web/sim/sim.cpp, with the same numbers).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadMode {
    Low = 0,
    /// Pulled up.
    High = 1,
    /// The level of another GPIO's output.
    Wire = 2,
    /// An open-drain bus with a pull-up: low when any of its pads is driven
    /// low.
    Bus = 3,
    /// A square wave.
    Clock = 4,
}

impl PadMode {
    /// A mode by its name in the page.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "low" => Some(PadMode::Low),
            "high" => Some(PadMode::High),
            "wire" => Some(PadMode::Wire),
            "bus" => Some(PadMode::Bus),
            "clock" => Some(PadMode::Clock),
            _ => None,
        }
    }

    pub fn as_name(self) -> &'static str {
        match self {
            PadMode::Low => "low",
            PadMode::High => "high",
            PadMode::Wire => "wire",
            PadMode::Bus => "bus",
            PadMode::Clock => "clock",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_reads_back() {
        for mode in [
            PadMode::Low,
            PadMode::High,
            PadMode::Wire,
            PadMode::Bus,
            PadMode::Clock,
        ] {
            assert_eq!(PadMode::from_name(mode.as_name()), Some(mode));
        }
    }

    #[test]
    fn another_name_is_refused() {
        assert_eq!(PadMode::from_name("Low"), None);
    }
}
