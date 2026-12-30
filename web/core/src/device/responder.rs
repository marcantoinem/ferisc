//! The devices that answer.

/// What a device does to one pad.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PadDrive {
    pub gpio: u32,
    /// `None` where the device lets the pad go.
    pub level: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResponderState {
    /// Every pad that the device may drive.
    pub drives: Vec<PadDrive>,
    /// What the device did, a line a transfer.
    pub log: Vec<String>,
    /// Its memory from address 0, for a check.
    pub memory: Vec<u8>,
}

/// Responds to the chip on the pads.
///
/// # Assumptions
///
/// - It is shown every cycle, in order.
pub trait Responder {
    /// Takes one cycle of the pads: the first trace word, GPIO 0 to 7 from
    /// bit 0.
    fn respond(&mut self, pins: u32);

    fn state(&self) -> &ResponderState;
}
