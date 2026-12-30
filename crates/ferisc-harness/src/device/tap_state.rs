//! The state machine of a JTAG device.

/// The 16 states of a JTAG TAP controller (IEEE 1149.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TapState {
    Reset,
    Idle,
    SelectDr,
    CaptureDr,
    ShiftDr,
    Exit1Dr,
    PauseDr,
    Exit2Dr,
    UpdateDr,
    SelectIr,
    CaptureIr,
    ShiftIr,
    Exit1Ir,
    PauseIr,
    Exit2Ir,
    UpdateIr,
}

impl TapState {
    /// The state after a rising edge of TCK with TMS at `tms`.
    pub fn next(self, tms: bool) -> TapState {
        use TapState::*;
        match (self, tms) {
            (Reset, true) => Reset,
            (Reset, false) | (Idle, false) | (UpdateDr, false) | (UpdateIr, false) => Idle,
            (Idle, true) | (UpdateDr, true) | (UpdateIr, true) => SelectDr,
            (SelectDr, false) => CaptureDr,
            (SelectDr, true) => SelectIr,
            (CaptureDr, false) | (ShiftDr, false) | (Exit2Dr, false) => ShiftDr,
            (CaptureDr, true) | (ShiftDr, true) => Exit1Dr,
            (Exit1Dr, false) | (PauseDr, false) => PauseDr,
            (Exit1Dr, true) | (Exit2Dr, true) => UpdateDr,
            (PauseDr, true) => Exit2Dr,
            (SelectIr, false) => CaptureIr,
            (SelectIr, true) => Reset,
            (CaptureIr, false) | (ShiftIr, false) | (Exit2Ir, false) => ShiftIr,
            (CaptureIr, true) | (ShiftIr, true) => Exit1Ir,
            (Exit1Ir, false) | (PauseIr, false) => PauseIr,
            (Exit1Ir, true) | (Exit2Ir, true) => UpdateIr,
            (PauseIr, true) => Exit2Ir,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(tms: &[u8]) -> TapState {
        let step = |state: TapState, &tms: &u8| state.next(tms == 1);
        tms.iter().fold(TapState::Reset, step)
    }

    #[test]
    fn a_scan_captures_then_shifts_then_updates() {
        assert_eq!(after(&[0, 1, 0]), TapState::CaptureDr);
        assert_eq!(after(&[0, 1, 0, 0, 0]), TapState::ShiftDr);
        assert_eq!(after(&[0, 1, 0, 0, 0, 1, 1]), TapState::UpdateDr);
        assert_eq!(after(&[0, 1, 1, 0, 0, 1, 1]), TapState::UpdateIr);
    }

    #[test]
    fn a_paused_scan_goes_on() {
        assert_eq!(after(&[0, 1, 0, 1, 0, 1, 0]), TapState::ShiftDr);
        assert_eq!(after(&[0, 1, 1, 0, 1, 0, 1, 0]), TapState::ShiftIr);
    }

    #[test]
    fn five_clocks_with_tms_high_reset() {
        let paused = after(&[0, 1, 0, 1, 0]);
        assert_eq!(paused, TapState::PauseDr);
        assert_eq!(
            (0..5).fold(paused, |state, _| state.next(true)),
            TapState::Reset
        );
    }
}
