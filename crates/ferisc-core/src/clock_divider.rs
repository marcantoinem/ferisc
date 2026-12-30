//! The rate of the steps.

/// Fractions of a system clock cycle that the divider counts in.
const FRACTIONS_PER_CYCLE: u128 = 256;

/// The value of `CLKDIV` that gives a step rate: the step period in system
/// clock cycles, rounded to 1/256 of a cycle.
///
/// # Guarantees
///
/// Steps come every whole number of cycles of the period, or one more, at
/// the right rate on average.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockDivider {
    whole_cycles_minus_1: u16,
    fraction: u8,
}

impl ClockDivider {
    /// For one step at `step_hz` with a system clock of `clock_hz`. `None`
    /// when the period is under one cycle or over 65,536.
    pub fn from_rates(clock_hz: u64, step_hz: u64) -> Option<Self> {
        let step_hz = u128::from(step_hz);
        let fractions = u128::from(clock_hz) * FRACTIONS_PER_CYCLE + step_hz / 2;
        let period = fractions.checked_div(step_hz)?;
        let whole_cycles = period / FRACTIONS_PER_CYCLE;
        Some(ClockDivider {
            whole_cycles_minus_1: u16::try_from(whole_cycles.checked_sub(1)?).ok()?,
            fraction: (period % FRACTIONS_PER_CYCLE) as u8,
        })
    }

    /// `[15:0]` = whole cycles - 1, `[23:16]` = the fraction.
    pub fn to_clkdiv(self) -> u32 {
        u32::from(self.whole_cycles_minus_1) | u32::from(self.fraction) << 16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clkdiv(clock_hz: u64, step_hz: u64) -> Option<u32> {
        ClockDivider::from_rates(clock_hz, step_hz).map(ClockDivider::to_clkdiv)
    }

    #[test]
    fn the_period_is_rounded_to_a_256th_of_a_cycle() {
        // 9.765625 cycles.
        assert_eq!(clkdiv(60_000_000, 6_144_000), Some(8 | 196 << 16));
    }

    #[test]
    fn the_shortest_and_longest_periods() {
        assert_eq!(clkdiv(65_536, 65_536), Some(0));
        assert_eq!(clkdiv(65_536, 1), Some(0xFFFF));
    }

    #[test]
    fn rates_out_of_reach() {
        for (clock_hz, step_hz) in [
            (60_000_000, 600),
            (60_000_000, 120_000_000),
            (60_000_000, 0),
        ] {
            assert_eq!(clkdiv(clock_hz, step_hz), None, "{step_hz} Hz");
        }
    }
}
