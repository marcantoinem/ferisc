//! The walk through the code.

use super::FlowStep;
use crate::isa::{Instr, Op};
use crate::program::Program;
use std::collections::BTreeMap;

/// What a walk found. A path is made of instruction addresses, start and
/// end included.
#[derive(Default)]
pub struct Paths {
    /// Keyed and Ordered Usage: the first path found of each step count
    /// between two events.
    pub intervals: BTreeMap<u32, Vec<usize>>,
    /// Keyed and Ordered Usage: the same from a `wait` to an event.
    pub after_wait: BTreeMap<u32, Vec<usize>>,
    /// The first loop found without an event.
    pub eventless_loop: Option<Vec<usize>>,
    /// Address of the first jump through `pc`.
    pub computed_jump: Option<usize>,
}

/// Where a walk is: about to leave the instruction `index`.
#[derive(Clone, Copy)]
struct Position {
    from_wait: bool,
    index: usize,
    /// Since the start of the walk.
    steps: u32,
    side: Option<u8>,
}

/// What a walk meets at an instruction.
enum Arrival {
    Event,
    /// The next measure starts there.
    Wait,
    /// An instruction already on the path.
    Loop,
    Other,
}

/// Walks every path of a program between its events. Instructions are named
/// by their index in the program.
pub struct Walker {
    origin: usize,
    /// Position Usage: by instruction.
    code: Vec<Instr>,
    /// Position Usage: the instructions that can follow each one, none
    /// after a jump through `pc`.
    successors: Vec<Vec<usize>>,
    paths: Paths,
}

impl Walker {
    /// Panics when a word of `program` is a reserved encoding.
    pub fn new(program: &Program) -> Self {
        let origin = usize::from(program.origin);
        let flow: Vec<FlowStep> = program.control_flow().collect();
        let computed_jump = flow.iter().position(|step| step.next.is_none());
        Walker {
            origin,
            code: program
                .instrs()
                .map(|instr| instr.expect("a valid instruction"))
                .collect(),
            successors: flow
                .into_iter()
                .map(|step| {
                    step.next
                        .into_iter()
                        .flatten()
                        .map(|at| at - origin)
                        .collect()
                })
                .collect(),
            paths: Paths {
                computed_jump: computed_jump.map(|index| origin + index),
                ..Paths::default()
            },
        }
    }

    /// Walks from each event and each `wait` on a loop. Code that runs once
    /// (before the main loop) only sets things up: it is not measured.
    pub fn walk(mut self) -> Paths {
        let sides_before = self.sides_before();
        for start in 0..self.code.len() {
            if !self.is_on_loop(start) || !self.is_start(start, &sides_before[start]) {
                continue;
            }
            let position = Position {
                from_wait: matches!(self.code[start].op, Op::Wait { .. }),
                index: start,
                steps: 0,
                side: self.code[start].side,
            };
            self.walk_from(position, &mut vec![start]);
        }
        self.paths
    }
}

impl Walker {
    /// The side-set values that can come before each instruction.
    fn sides_before(&self) -> Vec<Vec<Option<u8>>> {
        let mut before = vec![Vec::new(); self.code.len()];
        before[0].push(None); // the entry
        for (instr, successors) in self.code.iter().zip(&self.successors) {
            for &next in successors {
                before[next].push(instr.side);
            }
        }
        before
    }

    fn is_on_loop(&self, start: usize) -> bool {
        let mut seen = vec![false; self.code.len()];
        let mut todo = self.successors[start].clone();
        while let Some(index) = todo.pop() {
            if index == start {
                return true;
            }
            if !std::mem::replace(&mut seen[index], true) {
                todo.extend(&self.successors[index]);
            }
        }
        false
    }

    /// Whether a measure starts at `index`, reached with one of `sides`.
    fn is_start(&self, index: usize, sides: &[Option<u8>]) -> bool {
        matches!(self.code[index].op, Op::Wait { .. })
            || self.touches_pins(index)
            || sides.iter().any(|&side| self.changes_side(index, side))
    }

    fn touches_pins(&self, index: usize) -> bool {
        let op = self.code[index].op;
        op.writes_pins() || op.samples_pins()
    }

    fn changes_side(&self, index: usize, before: Option<u8>) -> bool {
        let side = self.code[index].side;
        side.is_some() && side != before
    }

    /// Walks on until the next event or `wait` of every path. `path` holds
    /// the instructions from the start to `position`.
    fn walk_from(&mut self, position: Position, path: &mut Vec<usize>) {
        let instr = self.code[position.index];
        let left = Position {
            steps: position.steps + 1 + u32::from(instr.delay_steps),
            side: instr.side.or(position.side),
            ..position
        };
        for n in 0..self.successors[position.index].len() {
            let index = self.successors[position.index][n];
            path.push(index);
            match self.arrival(index, left.side, path) {
                Arrival::Event => self.record_event(left, path),
                Arrival::Wait => {}
                Arrival::Loop => self.record_loop(path),
                Arrival::Other => self.walk_from(Position { index, ..left }, path),
            }
            path.pop();
        }
    }

    /// `path` ends with `index`.
    fn arrival(&self, index: usize, side: Option<u8>, path: &[usize]) -> Arrival {
        if self.touches_pins(index) || self.changes_side(index, side) {
            return Arrival::Event;
        }
        if matches!(self.code[index].op, Op::Wait { .. }) {
            return Arrival::Wait;
        }
        if path[..path.len() - 1].contains(&index) {
            return Arrival::Loop;
        }
        Arrival::Other
    }

    fn record_event(&mut self, left: Position, path: &[usize]) {
        let origin = self.origin;
        let addresses = || path.iter().map(|index| origin + index).collect();
        let intervals = &mut self.paths.intervals;
        intervals.entry(left.steps).or_insert_with(addresses);
        if left.from_wait {
            let after_wait = &mut self.paths.after_wait;
            after_wait.entry(left.steps).or_insert_with(addresses);
        }
    }

    fn record_loop(&mut self, path: &[usize]) {
        let origin = self.origin;
        let eventless_loop = &mut self.paths.eventless_loop;
        eventless_loop.get_or_insert_with(|| path.iter().map(|index| origin + index).collect());
    }
}
