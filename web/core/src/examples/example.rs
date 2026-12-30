//! An example of the page.

use super::example_check::ExampleCheck;
use super::example_machine::ExampleMachine;
use super::example_pad::ExamplePad;
use super::experiment::Experiment;
use super::tx_queue::TxQueue;
use crate::catalog::Catalog;
use serde_json::{Value, json};

#[derive(Clone, Debug, PartialEq)]
pub struct Example {
    pub id: &'static str,
    pub title: &'static str,
    pub about: &'static str,
    pub machines: Vec<ExampleMachine>,
    /// The pads that are not pulled up.
    pub pads: Vec<ExamplePad>,
    /// What the host queues before enabling.
    pub tx: Vec<TxQueue>,
    /// Cycles to run after enabling for the example to show its point.
    pub run_cycles: u32,
    /// The waveform rows to show.
    pub rows: Vec<u32>,
    /// Setups; a parameter left out has its default.
    pub decoders: Vec<Value>,
    /// The setup of the device that starts with the run.
    pub device: Option<Value>,
    pub checks: Vec<ExampleCheck>,
    pub experiments: Vec<Experiment>,
}

impl Example {
    /// The example as the page loads it.
    pub fn to_value(&self) -> Value {
        let (decoders, devices) = (Catalog::of_decoders(), Catalog::of_devices());
        let enable = self
            .machines
            .iter()
            .fold(0, |mask, m| mask | 1 << m.state_machine);
        json!({
            "id": self.id,
            "title": self.title,
            "about": self.about,
            "sms": self.machines.iter().map(ExampleMachine::to_value).collect::<Value>(),
            "pads": self.pads.iter().map(|pad| pad.to_value()).collect::<Value>(),
            "tx": self.tx.iter().map(TxQueue::to_value).collect::<Value>(),
            "enable": enable,
            "run": self.run_cycles,
            "rows": self.rows,
            "decoders": self.decoders.iter().map(|d| decoders.to_filled(d)).collect::<Value>(),
            "device_auto": self.device.is_some(),
            "device": self.device.as_ref().map(|device| devices.to_filled(device)),
            "checks": self.checks.iter().map(ExampleCheck::to_value).collect::<Value>(),
            "experiments": self.experiments.iter().map(Experiment::to_value).collect::<Value>(),
        })
    }
}
