//! The control flow of a program.

use crate::isa::{Cond, Instr, Op};
use crate::program::Program;

/// What the walk assumes of one instruction. The formal proofs of each
/// program (`formal/program.sv`) check the chip against exactly this.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowStep {
    /// Addresses that can run next; `None` for a jump through `pc`, which
    /// can go anywhere.
    pub next: Option<Vec<usize>>,
    /// The instruction writes pins or has a side-set value.
    pub changes_pins: bool,
}

impl FlowStep {
    /// Of the instruction `instr` of `program`, at address `at`.
    pub(crate) fn from_instr(program: &Program, at: usize, instr: Instr) -> FlowStep {
        let first = usize::from(program.origin);
        let inside = first..first + program.len();
        let following = match at == usize::from(program.wrap_top) {
            true => usize::from(program.wrap_bottom),
            false => at + 1,
        };
        let next = match instr.op {
            op if op.writes_pc() => None,
            Op::Jmp { cond, target } => {
                let taken = (at & !31) | usize::from(target);
                let not_taken = (cond != Cond::Always).then_some(following);
                Some([Some(taken), not_taken])
            }
            _ => Some([Some(following), None]),
        };
        FlowStep {
            next: next.map(|next| {
                let next = next.into_iter().flatten();
                next.filter(|at| inside.contains(at)).collect()
            }),
            changes_pins: instr.op.writes_pins() || instr.side.is_some(),
        }
    }
}
