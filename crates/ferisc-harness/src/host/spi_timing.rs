//! Speed and phase of SCK.

/// How the host clocks SCK, in half periods of the system clock. SCK edges
/// fall between the edges of the system clock, never on them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpiTiming {
    /// Half a period of SCK: 1 is SCK = clk, the fastest the port allows; 2
    /// is clk / 2; an odd value makes SCK drift across the system clock.
    pub sck_half_ticks: usize,
    /// How late the transaction starts: 1 moves the SCK edges to the other
    /// half of the clock period.
    pub start_half_ticks: usize,
}

impl SpiTiming {
    /// System clock cycles that CS stays high after a transaction: what the
    /// port needs (docs/host-interface.md) for a write to have taken effect.
    pub const CS_HIGH_CYCLES: usize = 4;
}

impl Default for SpiTiming {
    fn default() -> Self {
        SpiTiming {
            sck_half_ticks: 1,
            start_half_ticks: 0,
        }
    }
}
