//! Static timing of a program: the number of steps between the events a
//! protocol's timing is made of, on every path through the code.
//!
//! An event is an instruction that writes output pins or pin directions
//! (`out`, `set` and `mov` to `pins` or `pindirs`), that changes the side-set
//! value, or that samples the input pins (`in pins`, `mov` from `pins`,
//! `jmp pin`). It happens at the step its instruction starts. A `wait`
//! is a synchronisation point: its own timing depends on the outside world,
//! so the analysis measures from the step it completes, never across it.
//! FIFO operations are taken not to stall (the host keeps up), and every
//! branch of a `jmp` is taken to be possible.
//!
//! [`intervals`] walks every path from every event and every `wait` on a
//! loop (code that runs once at the start only sets up) to the next event: the set of step counts it finds is what a protocol's timing
//! contract constrains. A loop with no event in it (a delay loop counted by
//! X or Y) makes the timing depend on data; a jump through `pc` makes it
//! unknown.

use crate::Program;
use crate::isa::{Cond, Instr, MovDest, MovSource, Op, OutDest, SetDest, InSource};
use std::collections::BTreeSet;

/// What the walk found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Timing {
    /// Steps from an event or a `wait` to the next event, on some path.
    pub intervals: BTreeSet<u32>,
    /// Steps from a `wait` to the next event.
    pub after_wait: BTreeSet<u32>,
    /// Some path loops with no event: an interval set by data (a delay
    /// loop on X or Y).
    pub data_dependent: bool,
    /// Some path jumps through `pc`.
    pub computed_jump: bool,
}

fn writes_pins(op: &Op) -> bool {
    matches!(
        op,
        Op::Out { dest: OutDest::Pins | OutDest::Pindirs, .. }
            | Op::Set { dest: SetDest::Pins | SetDest::Pindirs, .. }
            | Op::Mov { dest: MovDest::Pins, .. }
    )
}

fn samples_pins(op: &Op) -> bool {
    matches!(
        op,
        Op::In { source: InSource::Pins, .. } | Op::Mov { source: MovSource::Pins, .. } | Op::Jmp { cond: Cond::Pin, .. }
    )
}

struct Walker<'a> {
    program: &'a Program,
    code: Vec<Instr>,
    timing: Timing,
}

impl Walker<'_> {
    fn address(&self, index: usize) -> usize {
        usize::from(self.program.origin) + index
    }

    /// Indices of the instructions that can follow `index`.
    fn next(&mut self, index: usize) -> Vec<usize> {
        let at = self.address(index);
        let following = if at == usize::from(self.program.wrap_top) {
            usize::from(self.program.wrap_bottom)
        } else {
            at + 1
        };
        let mut next = Vec::new();
        match self.code[index].op {
            Op::Jmp { cond, target } => {
                next.push((at & !31) | usize::from(target));
                if cond != Cond::Always {
                    next.push(following);
                }
            }
            Op::Out { dest: OutDest::Pc, .. } | Op::Mov { dest: MovDest::Pc, .. } => {
                self.timing.computed_jump = true;
            }
            _ => next.push(following),
        }
        let origin = usize::from(self.program.origin);
        next.into_iter()
            .filter_map(|a| a.checked_sub(origin))
            .filter(|&i| i < self.code.len())
            .collect()
    }

    /// Whether `index` is an event when reached with side-set value `side`.
    fn is_event(&self, index: usize, side: Option<u8>) -> bool {
        let i = &self.code[index];
        writes_pins(&i.op) || samples_pins(&i.op) || (i.side.is_some() && i.side != side)
    }

    /// Walks on from `index` (already left, `steps` after the start), the
    /// side-set value being `side`, until the next event or `wait`.
    fn walk(&mut self, from_wait: bool, index: usize, steps: u32, side: Option<u8>, seen: &mut Vec<usize>) {
        let i = self.code[index];
        let steps = steps + 1 + u32::from(i.delay);
        let side = i.side.or(side);
        for n in self.next(index) {
            if self.is_event(n, side) {
                self.timing.intervals.insert(steps);
                if from_wait {
                    self.timing.after_wait.insert(steps);
                }
            } else if matches!(self.code[n].op, Op::Wait { .. }) {
                // The next measure starts there.
            } else if seen.contains(&n) {
                self.timing.data_dependent = true;
            } else {
                seen.push(n);
                self.walk(from_wait, n, steps, side, seen);
                seen.pop();
            }
        }
    }
}

/// The event intervals of `program` (see the module documentation).
pub fn intervals(program: &Program) -> Timing {
    let code: Vec<Instr> = program
        .instructions
        .iter()
        .map(|&w| Instr::decode(w, program.side_count).expect("a valid instruction"))
        .collect();
    let mut walker = Walker { program, code, timing: Timing::default() };
    // The side-set values that can come before each instruction.
    let n = walker.code.len();
    let mut before: Vec<Vec<Option<u8>>> = vec![Vec::new(); n];
    before[0].push(None); // the entry
    for i in 0..n {
        let side = walker.code[i].side;
        for next in walker.next(i) {
            before[next].push(side);
        }
    }
    // Steady state: the instructions on a loop. Code that runs once (before
    // the main loop) only sets things up; walks from it are not measured.
    let successors: Vec<Vec<usize>> = (0..n).map(|i| walker.next(i)).collect();
    let on_loop = |start: usize| {
        let mut seen = vec![false; n];
        let mut todo = successors[start].clone();
        while let Some(i) = todo.pop() {
            if i == start {
                return true;
            }
            if !std::mem::replace(&mut seen[i], true) {
                todo.extend(&successors[i]);
            }
        }
        false
    };
    for start in (0..n).filter(|&i| on_loop(i)) {
        let op = walker.code[start].op;
        let wait = matches!(op, Op::Wait { .. });
        let side = walker.code[start].side;
        let event = writes_pins(&op)
            || samples_pins(&op)
            || (side.is_some() && before[start].iter().any(|&b| b != side));
        if wait || event {
            let mut seen = vec![start];
            walker.walk(wait, start, 0, side, &mut seen);
        }
    }
    walker.timing
}
