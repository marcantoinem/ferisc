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
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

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
    /// A path (instruction addresses, start and end included) for each
    /// interval, each interval after a `wait`, and the first loop without
    /// an event.
    paths: BTreeMap<u32, Vec<usize>>,
    wait_paths: BTreeMap<u32, Vec<usize>>,
    loop_path: Option<Vec<usize>>,
    jump_at: Option<usize>,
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
                self.jump_at.get_or_insert(at);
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
        let origin = usize::from(self.program.origin);
        for n in self.next(index) {
            let path = || seen.iter().chain([&n]).map(|&i| origin + i).collect::<Vec<_>>();
            if self.is_event(n, side) {
                self.timing.intervals.insert(steps);
                if !self.paths.contains_key(&steps) {
                    let p = path();
                    self.paths.insert(steps, p);
                }
                if from_wait {
                    self.timing.after_wait.insert(steps);
                    if !self.wait_paths.contains_key(&steps) {
                        let p = path();
                        self.wait_paths.insert(steps, p);
                    }
                }
            } else if matches!(self.code[n].op, Op::Wait { .. }) {
                // The next measure starts there.
            } else if seen.contains(&n) {
                self.timing.data_dependent = true;
                if self.loop_path.is_none() {
                    self.loop_path = Some(path());
                }
            } else {
                seen.push(n);
                self.walk(from_wait, n, steps, side, seen);
                seen.pop();
            }
        }
    }
}

/// The control flow the walk assumes, by instruction address: for each
/// instruction of `program`, the addresses that can run next (`None` for a
/// jump through `pc`, which can go anywhere), and whether it can change the
/// pins (a pin write or a side-set value). The formal proofs of each
/// program (`formal/program.sv`) check the chip against exactly this.
pub fn flow(program: &Program) -> Vec<(Option<Vec<usize>>, bool)> {
    let mut walker = walk_setup(program);
    let origin = usize::from(program.origin);
    (0..walker.code.len())
        .map(|i| {
            let op = walker.code[i].op;
            let next = match op {
                Op::Out { dest: OutDest::Pc, .. } | Op::Mov { dest: MovDest::Pc, .. } => None,
                _ => Some(walker.next(i).into_iter().map(|n| origin + n).collect()),
            };
            (next, writes_pins(&op) || walker.code[i].side.is_some())
        })
        .collect()
}

/// The event intervals of `program` (see the module documentation).
pub fn intervals(program: &Program) -> Timing {
    walk(program).timing
}

fn walk_setup(program: &Program) -> Walker<'_> {
    let code: Vec<Instr> = program
        .instructions
        .iter()
        .map(|&w| Instr::decode(w, program.side_count).expect("a valid instruction"))
        .collect();
    Walker {
        program,
        code,
        timing: Timing::default(),
        paths: BTreeMap::new(),
        wait_paths: BTreeMap::new(),
        loop_path: None,
        jump_at: None,
    }
}

fn walk(program: &Program) -> Walker<'_> {
    let mut walker = walk_setup(program);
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
    walker
}

/// The timing a protocol allows a program: the step counts that may
/// separate two events (and an event from the `wait` before it), and
/// whether gaps set by data (a delay loop counted by X or Y, a busy time
/// the host chooses) are part of the protocol.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Contract {
    pub intervals: BTreeSet<u32>,
    pub after_wait: BTreeSet<u32>,
    pub data_dependent: bool,
    /// Jumps through `pc` (jump tables) accepted without being walked: the
    /// timing of their targets is then the program author's word.
    pub computed_jump: bool,
}

impl Contract {
    /// A contract allowing the step counts `intervals` between events.
    pub fn new(intervals: &[u32]) -> Self {
        Contract { intervals: intervals.iter().copied().collect(), ..Contract::default() }
    }

    /// Also allows `steps` from the completion of a `wait` to the next event.
    pub fn after_wait(mut self, steps: &[u32]) -> Self {
        self.after_wait.extend(steps);
        self
    }

    /// Accepts jumps through `pc` (a waiver: their targets are not walked).
    pub fn computed_jump(mut self) -> Self {
        self.computed_jump = true;
        self
    }

    /// Also allows gaps set by data (counted delay loops).
    pub fn data_dependent(mut self) -> Self {
        self.data_dependent = true;
        self
    }
}

/// Why a program breaks its contract. Each carries a path through the code
/// (instruction addresses, from the event or `wait` that starts it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Violation {
    /// Two events `steps` apart, a count the contract does not allow.
    Interval { steps: u32, path: Vec<usize> },
    /// An event `steps` after a `wait` completes, not allowed.
    AfterWait { steps: u32, path: Vec<usize> },
    /// A loop without an event, in a contract with no data-set gaps.
    DataDependent { path: Vec<usize> },
    /// A jump through `pc`: the walk cannot know the timing.
    ComputedJump { at: usize },
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = |p: &[usize]| p.iter().map(|a| a.to_string()).collect::<Vec<_>>().join(" -> ");
        match self {
            Violation::Interval { steps, path: p } => {
                write!(f, "events {steps} steps apart, not in the contract (path {})", path(p))
            }
            Violation::AfterWait { steps, path: p } => {
                write!(f, "an event {steps} steps after a wait, not in the contract (path {})", path(p))
            }
            Violation::DataDependent { path: p } => {
                write!(f, "a loop with no event, so a gap set by data (path {})", path(p))
            }
            Violation::ComputedJump { at } => write!(f, "a jump through pc at {at}: timing unknown"),
        }
    }
}

/// A program refused by [`certify`]: every way it breaks its contract.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub violations: Vec<Violation>,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "program refused:")?;
        for v in &self.violations {
            write!(f, "\n  - {v}")?;
        }
        Ok(())
    }
}

impl std::error::Error for Refusal {}

impl Violation {
    /// The instruction addresses of the path this violation follows.
    pub fn path(&self) -> &[usize] {
        match self {
            Violation::Interval { path, .. }
            | Violation::AfterWait { path, .. }
            | Violation::DataDependent { path } => path,
            Violation::ComputedJump { at } => std::slice::from_ref(at),
        }
    }

    /// The violation with its path told by source statement: `sources`
    /// holds the statement of each instruction, by address (as
    /// `Builder::finish_with_sources` gives them).
    pub fn describe(&self, sources: &[&str]) -> String {
        let at = |a: usize| match sources.get(a) {
            Some(source) => format!("`{source}`"),
            None => format!("instruction {a}"),
        };
        let path = self.path();
        let route = match (path.first(), path.last()) {
            (Some(&from), Some(&to)) if path.len() > 1 => {
                format!("from {} to {}", at(from), at(to))
            }
            (Some(&from), _) => format!("at {}", at(from)),
            _ => String::new(),
        };
        match self {
            Violation::Interval { steps, .. } => {
                format!("{steps} steps between events, which the contract does not allow, {route}")
            }
            Violation::AfterWait { steps, .. } => {
                format!(
                    "an event {steps} steps after a wait, which the contract does not allow, {route}"
                )
            }
            Violation::DataDependent { .. } => {
                format!("a loop with no event (a gap set by data) {route}")
            }
            Violation::ComputedJump { .. } => {
                format!("a jump through pc {route}: its timing cannot be checked")
            }
        }
    }
}

impl Contract {
    /// A contract from step counts of any integer type, as `#[program(timing(...))]`
    /// writes them; a count that does not fit is left out (no interval has it).
    pub fn from_steps<T: TryInto<u32>>(
        intervals: impl IntoIterator<Item = T>,
        after_wait: impl IntoIterator<Item = T>,
        data_dependent: bool,
        computed_jump: bool,
    ) -> Self {
        Contract {
            intervals: intervals
                .into_iter()
                .filter_map(|n| n.try_into().ok())
                .collect(),
            after_wait: after_wait
                .into_iter()
                .filter_map(|n| n.try_into().ok())
                .collect(),
            data_dependent,
            computed_jump,
        }
    }
}

/// Checks `program` against `contract` on every path through its code:
/// every interval between events (and after each `wait`) must be one the
/// contract allows, a loop without events needs a contract with data-set
/// gaps, and no jump may go through `pc`.
///
/// `formal/timing.sby` proves that the chip runs any program at exactly
/// the step counts this walk adds up (1 + delay a step), holding one back
/// only at a `wait`, at the line coder's bit clock, or at a FIFO, which
/// sets the FDEBUG stall flag. So a program this accepts never moves a pin
/// early or late while FDEBUG shows no stall: [`certify`] is the loader's
/// half of that guarantee, the host's FIFO service the other.
pub fn certify(program: &Program, contract: &Contract) -> Result<(), Refusal> {
    let w = walk(program);
    let mut violations = Vec::new();
    for (&steps, path) in &w.paths {
        if !contract.intervals.contains(&steps) {
            violations.push(Violation::Interval { steps, path: path.clone() });
        }
    }
    for (&steps, path) in &w.wait_paths {
        if !contract.after_wait.contains(&steps) {
            violations.push(Violation::AfterWait { steps, path: path.clone() });
        }
    }
    if let Some(path) = w.loop_path.filter(|_| !contract.data_dependent) {
        violations.push(Violation::DataDependent { path });
    }
    if let Some(at) = w.jump_at.filter(|_| !contract.computed_jump) {
        violations.push(Violation::ComputedJump { at });
    }
    if violations.is_empty() { Ok(()) } else { Err(Refusal { violations }) }
}
