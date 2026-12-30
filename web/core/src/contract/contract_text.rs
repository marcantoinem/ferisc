//! A contract as a person types it.

use ferisc::timing::{Contract, Timing};
use std::collections::BTreeSet;

/// A timing contract as text: the allowed step counts, then optional parts
/// after `;`: `8, 9; after wait 3; data gaps; jump table`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContractText(String);

impl ContractText {
    pub fn from_text(text: &str) -> Self {
        ContractText(text.trim().to_string())
    }

    /// The contract that a program of this timing meets exactly.
    pub fn from_timing(timing: &Timing) -> Self {
        let after_wait = timing
            .after_wait
            .first()
            .map(|_| format!("after wait {}", list(&timing.after_wait)));
        let data_gaps = timing.data_dependent.then(|| "data gaps".to_string());
        let jump_table = timing.computed_jump.then(|| "jump table".to_string());
        let parts = [
            Some(list(&timing.intervals)),
            after_wait,
            data_gaps,
            jump_table,
        ];
        ContractText(parts.into_iter().flatten().collect::<Vec<_>>().join("; "))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// # Errors
    ///
    /// When a part is neither step counts nor one of the words above.
    pub fn to_contract(&self) -> Result<Contract, String> {
        let parts = self
            .0
            .split(';')
            .map(str::trim)
            .filter(|part| !part.is_empty());
        parts
            .map(str::to_lowercase)
            .try_fold(Contract::default(), |contract, part| {
                with_part(contract, &part)
            })
    }
}

fn list(step_counts: &BTreeSet<u32>) -> String {
    step_counts
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

fn with_part(contract: Contract, part: &str) -> Result<Contract, String> {
    if let Some(after_wait) = part.strip_prefix("after wait") {
        return Ok(contract.after_wait(&step_counts(after_wait.trim_start_matches(':'))?));
    }
    if part.starts_with("data") {
        return Ok(contract.data_dependent());
    }
    if part.starts_with("jump") || part.starts_with("computed") {
        return Ok(contract.computed_jump());
    }
    let mut contract = contract;
    contract.intervals.extend(step_counts(part)?);
    Ok(contract)
}

fn step_counts(text: &str) -> Result<Vec<u32>, String> {
    let numbers = text.split([',', ' ']).filter(|number| !number.is_empty());
    let step_count = |number: &str| {
        number
            .parse()
            .map_err(|_| format!("'{number}' is not a step count"))
    };
    numbers.map(step_count).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_is_read() {
        let text = ContractText::from_text("8, 9; After wait: 3 4; data gaps; jump table");
        let contract = Contract::new(&[8, 9])
            .after_wait(&[3, 4])
            .data_dependent()
            .computed_jump();
        assert_eq!(text.to_contract(), Ok(contract));
    }

    #[test]
    fn another_word_is_refused() {
        let error = ContractText::from_text("8; x").to_contract();
        assert_eq!(error, Err("'x' is not a step count".to_string()));
    }

    #[test]
    fn the_text_of_a_timing_reads_back() {
        let timing = Timing {
            intervals: [8, 9].into(),
            after_wait: [3].into(),
            data_dependent: true,
            computed_jump: true,
        };
        let text = ContractText::from_timing(&timing);
        assert_eq!(text.as_str(), "8, 9; after wait 3; data gaps; jump table");
        assert_eq!(
            text.to_contract().map(|contract| contract.after_wait),
            Ok([3].into())
        );
    }
}
