//! What the pins did: the rows of the chip's trace, their levels, edges and
//! pulses, and runs of levels as waveforms.

mod cycle_span;
mod edge_list;
mod level_reader;
mod level_run;
mod row;
#[cfg(test)]
mod run_level_reader;
mod trace_level_reader;
mod waveform;

pub use cycle_span::CycleSpan;
pub use edge_list::{EdgeList, LevelEdge};
pub use level_reader::LevelReader;
pub use row::Row;
#[cfg(test)]
pub use run_level_reader::RunLevelReader;
pub use trace_level_reader::TraceLevelReader;
pub use waveform::{LevelDifference, Waveform};
