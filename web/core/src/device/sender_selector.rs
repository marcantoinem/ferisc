//! The device of a setup that sends.

use super::device_params::DeviceParams;
use super::level_sender::LevelSender;
use super::line_sender::LineSender;
use super::nec_sender::NecSender;
use super::ps2_sender::Ps2Sender;
use super::sender::Sender;
use super::uart_sender::UartSender;
use serde_json::Value;

/// Selects the sender that a device's setup `{type, params..}` names.
pub struct SenderSelector<'a> {
    setup: &'a Value,
}

impl<'a> SenderSelector<'a> {
    pub fn new(setup: &'a Value) -> Self {
        SenderSelector { setup }
    }

    /// `None` for a device that answers, or an unknown one.
    pub fn select(&self) -> Option<Box<dyn Sender>> {
        let params = DeviceParams::from_value(self.setup);
        match self.setup["type"].as_str()? {
            "uart" => Some(Box::new(UartSender::new(params))),
            "ps2" => Some(Box::new(Ps2Sender::new(params))),
            "nec" => Some(Box::new(NecSender::new(params))),
            "levels" => Some(Box::new(LevelSender::new(params))),
            "line" => Some(Box::new(LineSender::new(params))),
            _ => None,
        }
    }
}
