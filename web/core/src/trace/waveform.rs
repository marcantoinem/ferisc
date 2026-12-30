//! The levels of one pin over time.

use super::cycle_span::CycleSpan;
use super::level_reader::LevelReader;
use super::level_run::LevelRun;
use super::row::Row;

/// Where two waveforms part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelDifference {
    /// Cycles since the start of both.
    pub offset_cycles: u64,
    /// The level of the waveform that was compared.
    pub level: u32,
}

/// Runs of levels, one after the other.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Waveform {
    /// Arrival Usage: in time order. Position Usage: when two are compared.
    runs: Vec<LevelRun>,
}

impl Waveform {
    pub fn from_levels(levels: &impl LevelReader, row: Row, span: CycleSpan) -> Self {
        let mut waveform = Waveform::default();
        span.cycles()
            .for_each(|cycle| waveform.push(levels.read_level(row, cycle), 1));
        waveform
    }

    /// A waveform typed as `level cycles, ..`, each run kept as it is: two
    /// neighbours of one level stay two runs, and a run may be empty.
    pub fn from_words(words: &[u32]) -> Self {
        let to_run = |pair: &[u32; 2]| LevelRun {
            level: pair[0] & 1,
            length_cycles: u64::from(pair[1]),
        };
        Waveform {
            runs: words.as_chunks().0.iter().map(to_run).collect(),
        }
    }

    /// Adds a run at the end, or makes the last one longer when it has the
    /// same level; an empty run adds nothing.
    pub fn push(&mut self, level: u32, length_cycles: u64) {
        if length_cycles == 0 {
            return;
        }
        match self.runs.last_mut() {
            Some(last) if last.level == level => last.length_cycles += length_cycles,
            _ => self.runs.push(LevelRun {
                level,
                length_cycles,
            }),
        }
    }

    pub fn as_slice(&self) -> &[LevelRun] {
        &self.runs
    }

    pub fn is_empty(&self) -> bool {
        self.runs.is_empty()
    }

    pub fn length_cycles(&self) -> u64 {
        self.runs.iter().map(|run| run.length_cycles).sum()
    }

    /// The first cycle where the two differ, over what both cover.
    pub fn first_difference(&self, reference: &Waveform) -> Option<LevelDifference> {
        let (mut own, mut other) = (0, 0);
        let (mut own_left, mut other_left) = (0, 0);
        let mut offset_cycles = 0;
        while let (Some(a), Some(b)) = (self.runs.get(own), reference.runs.get(other)) {
            own_left = left_of(own_left, a);
            other_left = left_of(other_left, b);
            if a.level != b.level {
                return Some(LevelDifference {
                    offset_cycles,
                    level: a.level,
                });
            }
            let shared = own_left.min(other_left);
            offset_cycles += shared;
            own_left -= shared;
            other_left -= shared;
            own += usize::from(own_left == 0);
            other += usize::from(other_left == 0);
        }
        None
    }

    /// The runs as [`from_words`](Self::from_words) takes them.
    pub fn to_source(&self) -> String {
        let to_text = |run: &LevelRun| format!("{} {}", run.level, run.length_cycles);
        self.runs.iter().map(to_text).collect::<Vec<_>>().join(", ")
    }

    /// Its edges and its length, for a person.
    pub fn to_label(&self) -> String {
        match self.runs.len() {
            0 => "nothing".to_string(),
            2 => format!("1 edge in {} cycles", self.length_cycles()),
            count => format!("{} edges in {} cycles", count - 1, self.length_cycles()),
        }
    }
}

/// What is left of a run: `left_cycles`, or all of it when it just started.
fn left_of(left_cycles: u64, run: &LevelRun) -> u64 {
    match left_cycles {
        0 => run.length_cycles,
        _ => left_cycles,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_of_one_level_merge() {
        let mut waveform = Waveform::default();
        for (level, length_cycles) in [(0, 100), (1, 0), (0, 50), (1, 20)] {
            waveform.push(level, length_cycles);
        }
        assert_eq!(waveform.to_source(), "0 150, 1 20");
    }

    #[test]
    fn the_first_difference_is_found_across_split_runs() {
        let got = Waveform::from_words(&[1, 10, 0, 5, 1, 5]);
        let reference = Waveform::from_words(&[1, 4, 1, 6, 0, 7]);
        let difference = LevelDifference {
            offset_cycles: 15,
            level: 1,
        };
        assert_eq!(got.first_difference(&reference), Some(difference));
    }

    #[test]
    fn only_what_both_cover_is_compared() {
        let got = Waveform::from_words(&[1, 10, 0, 5]);
        assert_eq!(got.first_difference(&Waveform::from_words(&[1, 8])), None);
    }

    #[test]
    fn a_label_counts_the_edges() {
        let label = |words: &[u32]| Waveform::from_words(words).to_label();
        assert_eq!(label(&[]), "nothing");
        assert_eq!(label(&[1, 3]), "0 edges in 3 cycles");
        assert_eq!(label(&[1, 3, 0, 4]), "1 edge in 7 cycles");
    }
}
