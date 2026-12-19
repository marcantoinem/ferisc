//! Program builder: instructions with symbolic jump targets, resolved and
//! tidied by [`Builder::finish`]. The `#[program]` macro expands to calls to
//! this builder; it can also be used by hand.

use crate::config::Config;
use crate::isa::{
    Cond, InSource, Instr, MEMORY_WORDS, MovDest, MovOp, MovSource, Op, OutDest, PAGE_WORDS,
    SetDest, WaitSource,
};
use crate::program::Program;
use std::collections::HashMap;
use std::fmt;

/// A build-time integer operand: any primitive integer, or a `bool`.
pub trait Value: Copy {
    /// `None` when negative.
    fn value(self) -> Option<u64>;
}

macro_rules! value {
    ($($t:ty),*) => {$(
        impl Value for $t {
            fn value(self) -> Option<u64> {
                u64::try_from(self).ok()
            }
        }
    )*};
}
value!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize, bool);

/// What a `#[fragment]` function returns: its instructions, emitted where
/// a program calls it.
pub trait Fragment {
    fn emit(self, builder: &mut Builder);
}

impl<F: FnOnce(&mut Builder)> Fragment for F {
    fn emit(self, builder: &mut Builder) {
        self(builder)
    }
}

/// A position in the program, bound at most once with [`Builder::bind`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Label(usize);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildError {
    /// One message per problem, each starting with the statement it comes from.
    pub messages: Vec<String>,
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.messages.join("\n"))
    }
}

impl std::error::Error for BuildError {}

#[derive(Debug, Clone, Copy)]
enum Code {
    Op(Op),
    Jmp(Cond, Label),
}

#[derive(Debug, Clone, Copy)]
struct Item {
    code: Code,
    side: Option<u8>,
    delay: u8,
    /// Inserted by a control-flow construct: dropped when it would do nothing.
    synthetic: bool,
    context: &'static str,
}

#[derive(Debug)]
pub struct Builder {
    /// State machine settings for the program, checked by [`Builder::finish`].
    pub config: Config,
    side_count: u8,
    items: Vec<Item>,
    /// Index of the instruction each label points at (`items.len()` = the end).
    labels: Vec<Option<usize>>,
    names: Vec<(String, Label)>,
    wrap_bottom: Option<Label>,
    /// Bound just after the last instruction of the wrapped region.
    wrap_end: Option<Label>,
    context: &'static str,
    errors: Vec<String>,
    /// [`Builder::place`]: the label must end up at this address.
    places: Vec<(Label, usize, &'static str)>,
}

/// The instruction just emitted, to give it a side-set value or a delay.
pub struct Emitted<'a> {
    builder: &'a mut Builder,
    index: usize,
}

impl Emitted<'_> {
    /// Value written to the SIDE pins when the instruction starts.
    pub fn side(self, value: impl Value) -> Self {
        let side = self.builder.small(value, "side value");
        self.builder.items[self.index].side = Some(side);
        self
    }

    /// Steps to wait after the instruction completes.
    pub fn delay(self, steps: impl Value) -> Self {
        let delay = self.builder.small(steps, "delay");
        self.builder.items[self.index].delay = delay;
        self
    }

    /// Marks a jump as plumbing: [`Builder::finish`] removes it when it only
    /// reaches the instruction that would run next anyway, or cannot be reached.
    pub fn synthetic(self) -> Self {
        self.builder.items[self.index].synthetic = true;
        self
    }
}

impl Builder {
    /// A builder for a program with `side_set` side-set bits (0 to 5).
    pub fn new(side_set: impl Value) -> Self {
        let mut builder = Builder {
            config: Config::default(),
            side_count: 0,
            items: Vec::new(),
            labels: Vec::new(),
            names: Vec::new(),
            wrap_bottom: None,
            wrap_end: None,
            context: "program",
            errors: Vec::new(),
            places: Vec::new(),
        };
        match side_set.value() {
            Some(n @ 0..=5) => builder.side_count = n as u8,
            _ => builder.error("side_set takes 0 to 5 bits"),
        }
        builder
    }

    /// Names the source statement being built, for error messages.
    pub fn at(&mut self, context: &'static str) {
        self.context = context;
    }

    /// A build-time value for a [`Config`] field, 0 to 255.
    #[doc(hidden)]
    pub fn config_value(&mut self, value: impl Value, what: &str) -> u8 {
        let context = std::mem::replace(&mut self.context, "program options");
        let value = self.small(value, what);
        self.context = context;
        value
    }

    fn error(&mut self, message: impl fmt::Display) {
        self.errors.push(format!("`{}`: {message}", self.context));
    }

    fn small(&mut self, value: impl Value, what: &str) -> u8 {
        match value.value() {
            Some(v @ 0..=255) => v as u8,
            Some(v) => {
                self.error(format!("{what} {v} is out of range"));
                1
            }
            None => {
                self.error(format!("{what} is negative"));
                1
            }
        }
    }

    fn emit(&mut self, code: Code) -> Emitted<'_> {
        if let Code::Op(op) = code
            && let Err(message) = op.encode()
        {
            self.error(message);
        }
        self.items.push(Item {
            code,
            side: None,
            delay: 0,
            synthetic: false,
            context: self.context,
        });
        Emitted {
            index: self.items.len() - 1,
            builder: self,
        }
    }

    /// Emits any instruction. Jumps to labels go through [`Builder::jmp`].
    pub fn op(&mut self, op: Op) -> Emitted<'_> {
        self.emit(Code::Op(op))
    }

    pub fn label(&mut self) -> Label {
        self.labels.push(None);
        Label(self.labels.len() - 1)
    }

    /// Points `label` at the next instruction.
    pub fn bind(&mut self, label: Label) {
        if self.labels[label.0].replace(self.items.len()).is_some() {
            self.error("label bound twice");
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
        if self.names.iter().any(|(existing, _)| existing == name) {
            self.error(format!("label `{name}` defined twice"));
        }
        self.names.push((name.to_string(), label));
    }

    /// The next instruction is `wrap_bottom`.
    pub fn wrap_target(&mut self) {
        let here = self.here();
        if self.wrap_bottom.replace(here).is_some() {
            self.error("wrap target set twice");
        }
    }

    /// The previous instruction is `wrap_top`. A wrapped region with no
    /// instruction at all becomes a one-instruction idle loop.
    pub fn wrap(&mut self) {
        match self.wrap_bottom {
            Some(bottom) if self.labels[bottom.0] == Some(self.items.len()) => {
                self.jmp(Cond::Always, bottom);
            }
            Some(_) => {}
            None if self.items.is_empty() => self.error("wrap before any instruction"),
            None => {}
        }
        let here = self.here();
        if self.wrap_end.replace(here).is_some() {
            self.error("wrap set twice");
        }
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
        let polarity = match polarity.value() {
            Some(p @ 0..=1) => p == 1,
            _ => {
                self.error("wait polarity must be 0 or 1");
                false
            }
        };
        let index = self.small(index, "index");
        self.op(Op::Wait {
            polarity,
            source,
            index,
        })
    }

    /// `in`: shifts `count` bits of `source` into ISR.
    pub fn input(&mut self, source: InSource, count: impl Value) -> Emitted<'_> {
        let count = self.small(count, "bit count");
        self.op(Op::In { source, count })
    }

    /// `out`: shifts `count` bits out of OSR into `dest`.
    pub fn out(&mut self, dest: OutDest, count: impl Value) -> Emitted<'_> {
        let count = self.small(count, "bit count");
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
        let index = self.small(index, "irq index");
        self.op(Op::Irq { clear, index })
    }

    pub fn set(&mut self, dest: SetDest, value: impl Value) -> Emitted<'_> {
        let value = self.small(value, "set value");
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
        let address = match address.value() {
            Some(a) if a < MEMORY_WORDS as u64 => a as usize,
            _ => {
                self.error(format!("place: the address must be below {MEMORY_WORDS}"));
                return;
            }
        };
        let here = self.here();
        self.places.push((here, address, self.context));
    }

    /// Inserts the `nop`s that [`Builder::place`] asked for.
    fn apply_places(&mut self) {
        let places = std::mem::take(&mut self.places);
        let mut last = 0;
        for (label, address, context) in places {
            let index = self.position(label);
            if address < last {
                self.context = context;
                self.error(format!("place({address}) comes after place({last})"));
                continue;
            }
            last = address;
            if index > address {
                self.context = context;
                self.error(format!(
                    "place({address}): the code before it already takes {index} words"
                ));
                continue;
            }
            // Padding keeps the side-set pins as the instruction before left them.
            let side = if self.side_count > 0 {
                Some(
                    index
                        .checked_sub(1)
                        .and_then(|i| self.items[i].side)
                        .unwrap_or(0),
                )
            } else {
                None
            };
            let pad = Item {
                code: Code::Op(Op::NOP),
                side,
                delay: 0,
                synthetic: false,
                context,
            };
            let count = address - index;
            self.items
                .splice(index..index, std::iter::repeat_n(pad, count));
            for position in self.labels.iter_mut().flatten() {
                if *position >= index {
                    *position += count;
                }
            }
        }
    }

    fn position(&self, label: Label) -> usize {
        self.labels[label.0].unwrap_or(self.items.len())
    }

    /// Where the wrapped region starts and where it ends (exclusive).
    fn wrap_range(&self) -> (usize, usize) {
        let end = self
            .wrap_end
            .map_or(self.items.len(), |label| self.position(label));
        let bottom = self.wrap_bottom.map_or(0, |label| self.position(label));
        (
            if bottom >= self.items.len() {
                0
            } else {
                bottom
            },
            end,
        )
    }

    /// The instruction a jump to `label` lands on. Running off the end of the
    /// program goes to the wrap target, so that is where a label at the end points.
    fn resolve(&self, label: Label) -> usize {
        let position = self.position(label);
        if position >= self.items.len() {
            self.wrap_range().0
        } else {
            position
        }
    }

    /// The instruction that runs after instruction `index` when it does not jump.
    fn successor(&self, index: usize) -> usize {
        let (bottom, end) = self.wrap_range();
        if index + 1 == end || index + 1 == self.items.len() {
            bottom
        } else {
            index + 1
        }
    }

    fn remove(&mut self, index: usize) {
        self.items.remove(index);
        for position in self.labels.iter_mut().flatten() {
            if *position > index {
                *position -= 1;
            }
        }
    }

    /// Jumps to an unconditional jump go straight to its destination, then
    /// synthetic jumps that do nothing or cannot be reached are dropped.
    fn tidy(&mut self) {
        // Bounded: each pass either changes nothing or shortens a jump chain or the program.
        for _ in 0..4 * MEMORY_WORDS * MEMORY_WORDS {
            let mut changed = false;
            for index in 0..self.items.len() {
                let Code::Jmp(cond, target) = self.items[index].code else {
                    continue;
                };
                let landing = self.resolve(target);
                let hop = self.items[landing];
                if let Code::Jmp(Cond::Always, next) = hop.code
                    && hop.side.is_none()
                    && hop.delay == 0
                    && landing != index
                    && self.resolve(next) != landing
                    && self.resolve(next) != self.resolve(target)
                {
                    self.items[index].code = Code::Jmp(cond, next);
                    changed = true;
                }
            }
            let removable = (0..self.items.len()).find(|&index| {
                let item = self.items[index];
                let Code::Jmp(Cond::Always, target) = item.code else {
                    return false;
                };
                if !item.synthetic || item.delay != 0 || self.items.len() == 1 {
                    return false;
                }
                let (bottom, end) = self.wrap_range();
                // Removing the last instruction of a wrapped region that is
                // followed by more code would let its labels escape the region.
                let safe = index + 1 != end || end == self.items.len();
                let landing = self.resolve(target);
                let idle = item.side.is_none()
                    && landing != index
                    && landing == self.successor(index)
                    && safe;
                let targeted = self
                    .labels
                    .iter()
                    .flatten()
                    .any(|&position| position == index);
                let unreachable = index > 0
                    && matches!(self.items[index - 1].code, Code::Jmp(Cond::Always, _))
                    && !targeted
                    && index != bottom
                    && safe;
                idle || unreachable
            });
            if let Some(index) = removable {
                self.remove(index);
                changed = true;
            }
            if !changed {
                break;
            }
        }
    }

    pub fn finish(self) -> Result<Program, BuildError> {
        self.finish_with_sources().map(|(program, _)| program)
    }

    /// [`finish`](Self::finish), with the source statement of each
    /// instruction (the name last given to [`at`](Self::at) when it was
    /// emitted), by address.
    pub fn finish_with_sources(mut self) -> Result<(Program, Vec<&'static str>), BuildError> {
        self.tidy();
        self.apply_places();
        if self.items.is_empty() {
            self.context = "program";
            self.error("a program needs at least one instruction");
        }
        if self.items.len() > MEMORY_WORDS {
            self.context = self.items[MEMORY_WORDS].context;
            self.error(format!(
                "program has {} instructions, instruction memory holds {MEMORY_WORDS}",
                self.items.len()
            ));
        }
        let mut instructions = Vec::with_capacity(self.items.len());
        for index in 0..self.items.len() {
            let item = self.items[index];
            let op = match item.code {
                Code::Op(op) => op,
                Code::Jmp(cond, target) => {
                    let landing = self.resolve(target);
                    if landing / PAGE_WORDS != index / PAGE_WORDS {
                        self.context = item.context;
                        self.error(format!(
                            "jump from {index} to {landing} leaves the 32-word page of the jump; \
                             `jmp` reaches only its own page"
                        ));
                    }
                    Op::Jmp {
                        cond,
                        target: (landing % PAGE_WORDS) as u8,
                    }
                }
            };
            match (Instr {
                op,
                side: item.side,
                delay: item.delay,
            })
            .encode(self.side_count)
            {
                Ok(word) => instructions.push(word),
                // Operand errors were reported when the instruction was emitted.
                Err(_) if op.encode().is_err() => {}
                Err(message) => {
                    self.context = item.context;
                    if item.side.is_none()
                        && self.side_count > 0
                        && matches!(item.code, Code::Jmp(..))
                    {
                        self.error("this jump needs a side value: put `#[side(n)]` on the statement or `.side(n)` on its condition");
                    } else {
                        self.error(message);
                    }
                }
            }
        }
        self.context = "program options";
        for problem in self.config.problems() {
            self.error(problem);
        }
        if !self.errors.is_empty() {
            return Err(BuildError {
                messages: self.errors,
            });
        }
        let (bottom, end) = self.wrap_range();
        let labels: HashMap<String, u8> = self
            .names
            .iter()
            .map(|(name, label)| (name.clone(), self.resolve(*label) as u8))
            .collect();
        let sources = self.items.iter().map(|item| item.context).collect();
        Ok((
            Program {
                instructions,
                side_count: self.side_count,
                wrap_bottom: bottom as u8,
                wrap_top: (end.max(1) - 1) as u8,
                labels,
                origin: 0,
                config: self.config,
            },
            sources,
        ))
    }
}
