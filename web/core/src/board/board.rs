//! The board and what it runs.

use crate::answer::BuildAnswer;
use crate::chip::ChipDriver;
use crate::host::HostController;
use serde_json::Value;

/// A chip and the program that each state machine was loaded with.
pub struct Board<C: ChipDriver> {
    chip: C,
    /// Position Usage: by state machine.
    builds: [Option<BuildAnswer>; 4],
}

impl<C: ChipDriver> Board<C> {
    pub fn new(chip: C) -> Self {
        Board {
            chip,
            builds: Default::default(),
        }
    }

    pub fn chip(&self) -> &C {
        &self.chip
    }

    pub fn chip_mut(&mut self) -> &mut C {
        &mut self.chip
    }

    pub fn host_mut(&mut self) -> HostController<'_, C> {
        HostController::new(&mut self.chip)
    }

    /// What a state machine runs, if anything.
    ///
    /// # Panics
    ///
    /// When `state_machine` is over 3.
    pub fn build(&self, state_machine: u8) -> Option<&BuildAnswer> {
        self.builds[usize::from(state_machine)].as_ref()
    }

    /// Notes that a state machine runs `build`, or nothing.
    ///
    /// # Panics
    ///
    /// When `state_machine` is over 3.
    pub fn set_build(&mut self, state_machine: u8, build: Option<BuildAnswer>) {
        self.builds[usize::from(state_machine)] = build;
    }

    /// The program of each state machine, `null` for one that has none.
    pub fn to_programs_value(&self) -> Value {
        let to_value = |build: &Option<BuildAnswer>| build.clone().map(BuildAnswer::into_value);
        self.builds
            .iter()
            .map(|build| to_value(build).unwrap_or_default())
            .collect()
    }
}
