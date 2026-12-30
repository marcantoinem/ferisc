//! The builder itself.

use super::item::{Code, Item, Place};
use super::linker::Linker;
use super::reporter::Reporter;
use super::{BuildError, Emitted, Label, Value};
use crate::config::Config;
use crate::isa::{
    Cond, InSource, MEMORY_WORDS, MovDest, MovOp, MovSource, Op, OutDest, SetDest, WaitSource,
};
use crate::program::Program;

/// A program under construction.
///
/// # Assumptions
///
/// Every [`Label`] given to a function comes from this builder.
///
/// # Guarantees
///
/// - A mistake (an operand out of range, a label bound twice...) does not
///   stop the construction: [`finish`](Self::finish) reports them all, each
///   with the statement last named with [`at`](Self::at).
/// - Instructions keep the order they were emitted in.
#[derive(Debug)]
pub struct Builder {
    config: Config,
    linker: Linker,
    reporter: Reporter,
}

impl Builder {
    /// A builder for a program with `side_set` side-set bits (0 to 5).
    pub fn new(side_set: impl Value) -> Self {
        let side_count = at_most(side_set, 5);
        let mut reporter = Reporter::new();
        if side_count.is_none() {
            reporter.report("side_set takes 0 to 5 bits");
        }
        Builder {
            config: Config::default(),
            linker: Linker::new(side_count.unwrap_or(0)),
            reporter,
        }
    }

    /// State machine settings for the program, checked by
    /// [`finish`](Self::finish).
    pub fn config_mut(&mut self) -> &mut Config {
        &mut self.config
    }

    /// Names the source statement being built, for error messages.
    pub fn at(&mut self, statement: &'static str) {
        self.reporter.enter(statement);
    }

    /// `value` for the [`Config`] field `what`, which holds 0 to 255.
    #[doc(hidden)]
    pub fn config_value(&mut self, value: impl Value, what: &str) -> u8 {
        self.byte_at("program options", value, what)
    }

    /// Emits any instruction. Jumps to labels go through [`Builder::jmp`].
    pub fn op(&mut self, op: Op) -> Emitted<'_> {
        if let Err(message) = op.to_word() {
            self.reporter.report(message);
        }
        self.emit(Code::Op(op))
    }

    pub fn label(&mut self) -> Label {
        self.linker.add_label()
    }

    /// Points `label` at the next instruction.
    pub fn bind(&mut self, label: Label) {
        if self.linker.bind(label).is_some() {
            self.reporter.report("label bound twice");
        }
    }

    /// A label already pointing at the next instruction.
    pub fn here(&mut self) -> Label {
        let label = self.label();
        self.bind(label);
        label
    }

    /// Exports `label` as [`Program::label`]`(name)`.
    pub fn name(&mut self, label: Label, name: &str) {
        if self.linker.has_name(name) {
            self.reporter
                .report(format_args!("label `{name}` defined twice"));
        }
        self.linker.add_name(name.to_string(), label);
    }

    /// The next instruction is `wrap_bottom`.
    pub fn wrap_target(&mut self) {
        let here = self.here();
        if self.linker.set_wrap_bottom(here).is_some() {
            self.reporter.report("wrap target set twice");
        }
    }

    /// The previous instruction is `wrap_top`. A wrapped region with no
    /// instruction at all becomes a one-instruction idle loop.
    pub fn wrap(&mut self) {
        if let Some(bottom) = self.linker.empty_wrap_region() {
            self.jmp(Cond::Always, bottom);
        }
        self.end_wrap()
    }

    pub fn jmp(&mut self, cond: Cond, target: Label) -> Emitted<'_> {
        self.emit(Code::Jmp(cond, target))
    }

    /// `wait`: stalls until the source equals `polarity` (0 or 1).
    pub fn wait(
        &mut self,
        polarity: impl Value,
        source: WaitSource,
        index: impl Value,
    ) -> Emitted<'_> {
        let level = at_most(polarity, 1);
        if level.is_none() {
            self.reporter.report("wait polarity must be 0 or 1");
        }
        let index = self.byte(index, "index");
        self.op(Op::Wait {
            polarity: level == Some(1),
            source,
            index,
        })
    }

    /// `in`: shifts `count` bits of `source` into ISR.
    pub fn input(&mut self, source: InSource, count: impl Value) -> Emitted<'_> {
        let count = self.byte(count, "bit count");
        self.op(Op::In { source, count })
    }

    /// `out`: shifts `count` bits out of OSR into `dest`.
    pub fn out(&mut self, dest: OutDest, count: impl Value) -> Emitted<'_> {
        let count = self.byte(count, "bit count");
        self.op(Op::Out { dest, count })
    }

    pub fn push(&mut self, if_full: bool, block: bool) -> Emitted<'_> {
        self.op(Op::Push { if_full, block })
    }

    pub fn pull(&mut self, if_empty: bool, block: bool) -> Emitted<'_> {
        self.op(Op::Pull { if_empty, block })
    }

    pub fn mov(&mut self, dest: MovDest, op: MovOp, source: MovSource) -> Emitted<'_> {
        self.op(Op::Mov { dest, op, source })
    }

    pub fn irq(&mut self, clear: bool, index: impl Value) -> Emitted<'_> {
        let index = self.byte(index, "irq index");
        self.op(Op::Irq { clear, index })
    }

    pub fn set(&mut self, dest: SetDest, value: impl Value) -> Emitted<'_> {
        let value = self.byte(value, "set value");
        self.op(Op::Set { dest, value })
    }

    pub fn nop(&mut self) -> Emitted<'_> {
        self.op(Op::NOP)
    }

    /// The next instruction goes at `address` (from the program's origin):
    /// [`Builder::finish`] fills the gap with `nop`s, after its clean-ups, so
    /// the address holds whatever the program around it becomes. It is an
    /// error if the code before already reaches past `address`.
    ///
    /// This is how a program puts a jump table where its `mov pc` or `out pc`
    /// expects it, or starts code on a new 32-word page.
    pub fn place(&mut self, address: impl Value) {
        match at_most(address, (MEMORY_WORDS - 1) as u8) {
            Some(address) => self.place_at(address),
            None => self.reporter.report(format_args!(
                "place: the address must be below {MEMORY_WORDS}"
            )),
        }
    }

    /// The program, with its jumps resolved.
    ///
    /// # Errors
    ///
    /// [`BuildError`], with a message per mistake reported during the
    /// construction, jump out of its 32-word page, value that does not fit
    /// the instruction or the control registers, and for a program that is
    /// empty or longer than instruction memory.
    pub fn finish(self) -> Result<Program, BuildError> {
        self.finish_with_sources().map(|(program, _)| program)
    }

    /// [`finish`](Self::finish), with the source statement of each
    /// instruction (the name last given to [`at`](Self::at) when it was
    /// emitted), by address.
    ///
    /// # Errors
    ///
    /// Those of [`finish`](Self::finish).
    pub fn finish_with_sources(mut self) -> Result<(Program, Vec<&'static str>), BuildError> {
        let linked = self.linker.link(self.config, &mut self.reporter);
        for problem in self.config.problems() {
            self.reporter.report_at("program options", problem);
        }
        self.reporter.into_result()?;
        Ok(linked)
    }
}

impl Builder {
    pub(crate) fn item_mut(&mut self, index: usize) -> &mut Item {
        self.linker.item_mut(index)
    }

    /// `value` as an operand called `what`: a valid stand-in when it does
    /// not fit, which is reported.
    pub(crate) fn byte(&mut self, value: impl Value, what: &str) -> u8 {
        self.byte_at(self.reporter.statement(), value, what)
    }

    fn byte_at(&mut self, statement: &str, value: impl Value, what: &str) -> u8 {
        to_byte(value, what).unwrap_or_else(|problem| {
            self.reporter.report_at(statement, problem);
            1
        })
    }

    fn emit(&mut self, code: Code) -> Emitted<'_> {
        let index = self.linker.add_item(Item {
            code,
            side: None,
            delay_steps: 0,
            synthetic: false,
            statement: self.reporter.statement(),
        });
        Emitted::new(self, index)
    }

    fn end_wrap(&mut self) {
        if self.linker.is_wrap_before_code() {
            self.reporter.report("wrap before any instruction");
        }
        let here = self.here();
        if self.linker.set_wrap_end(here).is_some() {
            self.reporter.report("wrap set twice");
        }
    }

    fn place_at(&mut self, address: u8) {
        let label = self.here();
        self.linker.add_place(Place {
            label,
            address: usize::from(address),
            statement: self.reporter.statement(),
        });
    }
}

/// `value` when it is 0 to `max`.
fn at_most(value: impl Value, max: u8) -> Option<u8> {
    let byte = u8::try_from(value.value()?).ok()?;
    (byte <= max).then_some(byte)
}

fn to_byte(value: impl Value, what: &str) -> Result<u8, String> {
    let value = value.value().ok_or_else(|| format!("{what} is negative"))?;
    u8::try_from(value).map_err(|_| format!("{what} {value} is out of range"))
}
