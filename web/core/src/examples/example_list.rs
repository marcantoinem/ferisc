//! Every example.

use super::blink_example_builder::BlinkExampleBuilder;
use super::counter_example_builder::CounterExampleBuilder;
use super::dmx512_example_builder::Dmx512ExampleBuilder;
use super::ethernet_example_builder::EthernetExampleBuilder;
use super::ethernet_rx_example_builder::EthernetRxExampleBuilder;
use super::example_builder::ExampleBuilder;
use super::four_example_builder::FourExampleBuilder;
use super::i2c_eeprom_example_builder::I2cEepromExampleBuilder;
use super::i2c_example_builder::I2cExampleBuilder;
use super::nec_example_builder::NecExampleBuilder;
use super::ps2_example_builder::Ps2ExampleBuilder;
use super::quadrature_example_builder::QuadratureExampleBuilder;
use super::spi_example_builder::SpiExampleBuilder;
use super::uart_example_builder::UartExampleBuilder;
use super::uart_rx_example_builder::UartRxExampleBuilder;
use super::ws2812_example_builder::Ws2812ExampleBuilder;
use serde_json::Value;

/// The examples of the page, in the order of its menu.
pub struct ExampleList {
    /// Arrival Usage: from the first of the menu on.
    builders: Vec<Box<dyn ExampleBuilder>>,
}

impl ExampleList {
    pub fn new() -> Self {
        ExampleList {
            builders: vec![
                Box::new(FourExampleBuilder),
                Box::new(BlinkExampleBuilder),
                Box::new(CounterExampleBuilder),
                Box::new(UartExampleBuilder),
                Box::new(UartRxExampleBuilder),
                Box::new(SpiExampleBuilder),
                Box::new(Ws2812ExampleBuilder),
                Box::new(Ps2ExampleBuilder),
                Box::new(NecExampleBuilder),
                Box::new(Dmx512ExampleBuilder),
                Box::new(I2cExampleBuilder),
                Box::new(I2cEepromExampleBuilder),
                Box::new(EthernetExampleBuilder),
                Box::new(EthernetRxExampleBuilder),
                Box::new(QuadratureExampleBuilder),
            ],
        }
    }

    pub fn to_value(&self) -> Value {
        self.builders
            .iter()
            .map(|builder| builder.build().to_value())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::MachineSetup;
    use crate::json_object::JsonObject;

    #[test]
    fn every_program_is_ready_to_load() {
        let examples = ExampleList::new().to_value();
        for example in examples.as_array().expect("a list") {
            for machine in JsonObject::from_value(example).objects("sms") {
                let setup = MachineSetup::from_json(machine);
                assert!(setup.is_ok(), "{}: {setup:?}", example["id"]);
            }
        }
    }
}
