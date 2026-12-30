//! Bit stuffing and NRZI.

use super::StuffRule;
use super::line_state::LineState;

/// Line code of one direction of a link.
#[derive(Debug, Clone, Copy, Default)]
pub struct LineCode {
    /// A zero is a change of level and a one none; otherwise the level is
    /// the bit.
    pub nrzi: bool,
    pub stuff: Option<StuffRule>,
}

impl LineCode {
    pub const CAN: LineCode = LineCode {
        nrzi: false,
        stuff: Some(StuffRule::Equal(5)),
    };
    pub const USB: LineCode = LineCode {
        nrzi: true,
        stuff: Some(StuffRule::Ones(6)),
    };
    pub const HDLC: LineCode = LineCode {
        nrzi: false,
        stuff: Some(StuffRule::Ones(5)),
    };

    /// Line levels for `bits`, starting from an idle line at `idle`. A run
    /// that ends the stream still gets its stuff bit.
    pub fn encode(self, bits: &[bool], idle: bool) -> Vec<bool> {
        let mut line = Vec::new();
        let mut state = Self::idle_state(idle);
        for &bit in bits {
            // NRZI is its own inverse.
            state = self.after(state, self.translate(state.level, bit));
            line.push(state.level);
            let stuffed = self.stuffed(state);
            line.extend(stuffed.map(|state| state.level));
            state = stuffed.unwrap_or(state);
        }
        line
    }

    /// Data bits of a line that carries `count` of them, starting from an
    /// idle line at `idle`. Returns the bits and the number of levels used,
    /// or the index of the level that broke the stuffing rule.
    pub fn decode(
        self,
        line: &[bool],
        count: usize,
        idle: bool,
    ) -> Result<(Vec<bool>, usize), usize> {
        let mut bits = Vec::new();
        let mut state = Self::idle_state(idle);
        let mut levels = line.iter().copied().enumerate();
        while bits.len() < count {
            let Some((_, level)) = levels.next() else {
                break;
            };
            bits.push(self.translate(state.level, level));
            state = self.after(state, level);
            let Some(stuffed) = self.stuffed(state) else {
                continue;
            };
            let Some((index, level)) = levels.next() else {
                break;
            };
            if level != stuffed.level {
                return Err(index);
            }
            state = stuffed;
        }
        Ok((bits, line.len() - levels.len()))
    }
}

impl LineCode {
    fn idle_state(idle: bool) -> LineState {
        LineState {
            level: idle,
            run_count: 0,
        }
    }

    /// The level of the bit `value`, or the bit of the level `value`, on a
    /// line that was at `previous`.
    fn translate(self, previous: bool, value: bool) -> bool {
        match self.nrzi {
            true => previous == value,
            false => value,
        }
    }

    /// The line after a data bit put it at `level`.
    fn after(self, state: LineState, level: bool) -> LineState {
        let counts = match self.stuff {
            Some(StuffRule::Equal(_)) => state.run_count > 0 && level == state.level,
            Some(StuffRule::Ones(_)) => self.translate(state.level, level),
            None => false,
        };
        // An equal level that does not extend a run starts one.
        let first = usize::from(matches!(self.stuff, Some(StuffRule::Equal(_))));
        LineState {
            level,
            run_count: match counts {
                true => state.run_count + 1,
                false => first,
            },
        }
    }

    /// The line after a stuff bit, if one is due.
    fn stuffed(self, state: LineState) -> Option<LineState> {
        match self.stuff {
            Some(StuffRule::Equal(n)) if state.run_count == n => Some(LineState {
                level: !state.level,
                run_count: 1,
            }),
            // A zero data bit.
            Some(StuffRule::Ones(n)) if state.run_count == n => Some(LineState {
                level: self.translate(state.level, false),
                run_count: 0,
            }),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bits(text: &str) -> Vec<bool> {
        text.chars()
            .filter(|c| !c.is_whitespace())
            .map(|c| c == '1')
            .collect()
    }

    /// Five equal levels take a stuff bit, which starts the next run.
    #[test]
    fn can_stuffs_equal_levels() {
        let line = |data: &str| LineCode::CAN.encode(&bits(data), true);
        assert_eq!(line("00000 0000 1"), bits("00000 1 0000 1"));
        assert_eq!(line("11111 0000 1111 0"), bits("11111 0 0000 1 1111 0 0"));
        assert_eq!(line("0 11111"), bits("0 11111 0"));
    }

    #[test]
    fn can_drops_the_stuff_bits() {
        let line = bits("11111 0 0000 1 1111 0 0");
        let data = bits("11111 0000 1111 0");
        assert_eq!(LineCode::CAN.decode(&line, 14, true), Ok((data, 17)));
    }

    /// SYNC 00000001 from idle J (high here) is KJKJKJKK; six ones hold the
    /// level, then a stuffed zero toggles it.
    #[test]
    fn usb_toggles_on_zeros() {
        let line = |data: &str| LineCode::USB.encode(&bits(data), true);
        assert_eq!(line("00000001"), bits("01010100"));
        assert_eq!(line("0 111111 1"), bits("0 000000 1 1"));
    }

    #[test]
    fn usb_decodes_what_it_encodes() {
        let data = bits("0111111 1101 111111");
        let line = LineCode::USB.encode(&data, true);
        assert_eq!(
            LineCode::USB.decode(&line, data.len(), true),
            Ok((data, 19))
        );
    }

    #[test]
    fn a_missing_stuff_bit_is_found() {
        assert_eq!(LineCode::CAN.decode(&bits("000000"), 6, true), Err(5));
        assert_eq!(LineCode::USB.decode(&bits("0 0000000"), 8, true), Err(7));
    }

    /// The line ends before the last bits, or before a stuff bit.
    #[test]
    fn a_short_line_gives_the_bits_it_has() {
        let short = |line: &str| LineCode::CAN.decode(&bits(line), 9, true);
        assert_eq!(short("010"), Ok((bits("010"), 3)));
        assert_eq!(short("00000"), Ok((bits("00000"), 5)));
    }
}
