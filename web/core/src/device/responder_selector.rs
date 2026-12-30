//! The device of a setup that answers.

use super::device_params::DeviceParams;
use super::eeprom_responder::EepromResponder;
use super::responder::Responder;
use serde_json::Value;

/// Selects the responder that a device's setup `{type, params..}` names.
pub struct ResponderSelector<'a> {
    setup: &'a Value,
}

impl<'a> ResponderSelector<'a> {
    pub fn new(setup: &'a Value) -> Self {
        ResponderSelector { setup }
    }

    /// `None` for a device that only sends, or an unknown one.
    pub fn select(&self) -> Option<Box<dyn Responder>> {
        match self.setup["type"].as_str()? {
            "i2c-eeprom" => {
                let params = DeviceParams::from_value(self.setup);
                let content = self.setup["data"].as_str().map(|_| params.bytes("data"));
                Some(Box::new(EepromResponder::new(
                    params,
                    content.unwrap_or_default(),
                )))
            }
            _ => None,
        }
    }
}
