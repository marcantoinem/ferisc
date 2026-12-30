//! Gives every instruction its address.

use super::Label;
use super::item::{Code, Item, Place};
use super::reporter::Reporter;
use crate::config::Config;
use crate::isa::{Cond, Instr, MEMORY_WORDS, Op, PAGE_WORDS};
use crate::program::Program;

/// Clean-up passes before [`Linker::link`] stops looking for more. Each pass
/// shortens a jump chain or the program, so none needs as many.
const MAX_PASSES: usize = 4 * MEMORY_WORDS * MEMORY_WORDS;

/// Links instructions that jump to labels into a program: drops the jumps
/// that do nothing, puts code where [`Place`]s ask, resolves the labels.
#[derive(Debug)]
pub struct Linker {
    side_count: u8,
    /// Position Usage: by address.
    items: Vec<Item>,
    /// Position Usage: by label, the index of the instruction it points at
    /// (`items.len()` = the end).
    labels: Vec<Option<usize>>,
    /// Arrival Usage: the exported labels.
    names: Vec<(String, Label)>,
    /// Arrival Usage: in program order.
    places: Vec<Place>,
    wrap_bottom: Option<Label>,
    /// Bound just after the last instruction of the wrapped region.
    wrap_end: Option<Label>,
}

impl Linker {
    /// `side_count` is 0 to 5.
    pub fn new(side_count: u8) -> Self {
        Linker {
            side_count,
            items: Vec::new(),
            labels: Vec::new(),
            names: Vec::new(),
            places: Vec::new(),
            wrap_bottom: None,
            wrap_end: None,
        }
    }

    /// The index of the new item.
    pub fn add_item(&mut self, item: Item) -> usize {
        self.items.push(item);
        self.items.len() - 1
    }

    pub fn item_mut(&mut self, index: usize) -> &mut Item {
        &mut self.items[index]
    }

    pub fn add_label(&mut self) -> Label {
        self.labels.push(None);
        Label::from_index(self.labels.len() - 1)
    }

    /// Points `label` at the next item. Returns where it pointed before.
    pub fn bind(&mut self, label: Label) -> Option<usize> {
        self.labels[label.as_index()].replace(self.items.len())
    }

    pub fn has_name(&self, name: &str) -> bool {
        self.names.iter().any(|(known, _)| known == name)
    }

    pub fn add_name(&mut self, name: String, label: Label) {
        self.names.push((name, label));
    }

    /// The labels of successive places are bound in program order.
    pub fn add_place(&mut self, place: Place) {
        self.places.push(place);
    }

    /// Returns the label set before.
    pub fn set_wrap_bottom(&mut self, label: Label) -> Option<Label> {
        self.wrap_bottom.replace(label)
    }

    /// Returns the label set before.
    pub fn set_wrap_end(&mut self, label: Label) -> Option<Label> {
        self.wrap_end.replace(label)
    }

    /// The bottom of the wrapped region while no item follows it.
    pub fn empty_wrap_region(&self) -> Option<Label> {
        self.wrap_bottom
            .filter(|bottom| self.labels[bottom.as_index()] == Some(self.items.len()))
    }

    /// Whether a region that ended here would have no start and no item.
    pub fn is_wrap_before_code(&self) -> bool {
        self.wrap_bottom.is_none() && self.items.is_empty()
    }

    /// The program and the source statement of each instruction, meaningful
    /// when nothing is reported.
    pub fn link(
        &mut self,
        config: Config,
        reporter: &mut Reporter,
    ) -> (Program, Vec<&'static str>) {
        self.tidy();
        self.apply_places(reporter);
        self.report_size(reporter);
        let instructions = (0..self.items.len())
            .map(|index| self.encode(index, reporter))
            .collect();
        let (bottom, end) = self.wrap_range();
        let program = Program {
            instructions,
            side_count: self.side_count,
            wrap_bottom: bottom as u8,
            wrap_top: (end.max(1) - 1) as u8,
            labels: self
                .names
                .iter()
                .map(|(name, label)| (name.clone(), self.resolve(*label) as u8))
                .collect(),
            origin: 0,
            config,
        };
        (
            program,
            self.items.iter().map(|item| item.statement).collect(),
        )
    }
}

impl Linker {
    fn position(&self, label: Label) -> usize {
        self.labels[label.as_index()].unwrap_or(self.items.len())
    }

    /// Where the wrapped region starts and where it ends (exclusive). A
    /// region that starts at the end of the program starts at its beginning.
    fn wrap_range(&self) -> (usize, usize) {
        let position = |label| self.position(label);
        let bottom = self
            .wrap_bottom
            .map(position)
            .filter(|&bottom| bottom < self.items.len());
        (
            bottom.unwrap_or(0),
            self.wrap_end.map_or(self.items.len(), position),
        )
    }

    /// The instruction a jump to `label` lands on. Running off the end of the
    /// program goes to the wrap target, so that is where a label at the end points.
    fn resolve(&self, label: Label) -> usize {
        let position = self.position(label);
        if position >= self.items.len() {
            return self.wrap_range().0;
        }
        position
    }

    /// The instruction that runs after instruction `index` when it does not jump.
    fn successor(&self, index: usize) -> usize {
        let (bottom, end) = self.wrap_range();
        let next = index + 1;
        if next == end || next == self.items.len() {
            return bottom;
        }
        next
    }

    /// Jumps to an unconditional jump go straight to its destination, then
    /// synthetic jumps that do nothing or cannot be reached are dropped.
    fn tidy(&mut self) {
        for _ in 0..MAX_PASSES {
            let shortened = self.shorten_jumps();
            let dropped = self.drop_removable();
            if !shortened && !dropped {
                return;
            }
        }
    }

    /// Whether a jump changed.
    fn shorten_jumps(&mut self) -> bool {
        let mut changed = false;
        for index in 0..self.items.len() {
            let shorter = self.shortened(index);
            changed |= shorter.is_some();
            self.items[index].code = shorter.unwrap_or(self.items[index].code);
        }
        changed
    }

    /// The jump at `index` past the plain jump it lands on.
    fn shortened(&self, index: usize) -> Option<Code> {
        let Code::Jmp(cond, target) = self.items[index].code else {
            return None;
        };
        let landing = self.resolve(target);
        let hop = self.items[landing];
        let Code::Jmp(Cond::Always, next) = hop.code else {
            return None;
        };
        let plain = hop.side.is_none() && hop.delay_steps == 0;
        let advances = landing != index && self.resolve(next) != landing;
        (plain && advances).then_some(Code::Jmp(cond, next))
    }

    /// Whether a jump was dropped: the first one that can be.
    fn drop_removable(&mut self) -> bool {
        let removable = (0..self.items.len()).find(|&index| self.is_removable(index));
        if let Some(index) = removable {
            self.remove(index);
        }
        removable.is_some()
    }

    fn is_removable(&self, index: usize) -> bool {
        let item = self.items[index];
        let Code::Jmp(Cond::Always, target) = item.code else {
            return false;
        };
        let plumbing = item.synthetic && item.delay_steps == 0 && self.items.len() > 1;
        // Removing the last instruction of a wrapped region that is
        // followed by more code would let its labels escape the region.
        let (_, end) = self.wrap_range();
        let contained = index + 1 != end || end == self.items.len();
        let useless = item.side.is_none() && self.is_idle(index, target);
        plumbing && contained && (useless || self.is_unreachable(index))
    }

    /// Whether the jump at `index` goes where the program goes without it.
    fn is_idle(&self, index: usize, target: Label) -> bool {
        let landing = self.resolve(target);
        landing != index && landing == self.successor(index)
    }

    fn is_unreachable(&self, index: usize) -> bool {
        let follows_jump =
            index > 0 && matches!(self.items[index - 1].code, Code::Jmp(Cond::Always, _));
        let targeted = self.labels.contains(&Some(index)) || index == self.wrap_range().0;
        follows_jump && !targeted
    }

    fn remove(&mut self, index: usize) {
        self.items.remove(index);
        for position in self.labels.iter_mut().flatten() {
            *position -= usize::from(*position > index);
        }
    }

    /// Inserts the `nop`s that the places ask for.
    fn apply_places(&mut self, reporter: &mut Reporter) {
        let mut reached = 0;
        for index in 0..self.places.len() {
            let place = self.places[index];
            self.pad_to(place, reached)
                .unwrap_or_else(|problem| reporter.report_at(place.statement, problem));
            reached = reached.max(place.address);
        }
    }

    /// `reached` is the highest address of the places before this one.
    fn pad_to(&mut self, place: Place, reached: usize) -> Result<(), String> {
        let (index, address) = (self.position(place.label), place.address);
        if address < reached {
            return Err(format!("place({address}) comes after place({reached})"));
        }
        if index > address {
            return Err(format!(
                "place({address}): the code before it already takes {index} words"
            ));
        }
        let count = address - index;
        let pad = Item {
            code: Code::Op(Op::NOP),
            side: (self.side_count > 0).then(|| self.side_before(index)),
            delay_steps: 0,
            synthetic: false,
            statement: place.statement,
        };
        self.items
            .splice(index..index, std::iter::repeat_n(pad, count));
        for position in self.labels.iter_mut().flatten() {
            *position += count * usize::from(*position >= index);
        }
        Ok(())
    }

    /// What the instruction before `index` leaves on the side-set pins.
    fn side_before(&self, index: usize) -> u8 {
        let previous = index.checked_sub(1).map(|index| self.items[index]);
        previous.and_then(|item| item.side).unwrap_or(0)
    }

    fn report_size(&self, reporter: &mut Reporter) {
        if self.items.is_empty() {
            reporter.report_at("program", "a program needs at least one instruction");
        }
        let Some(beyond) = self.items.get(MEMORY_WORDS) else {
            return;
        };
        reporter.report_at(
            beyond.statement,
            format_args!(
                "program has {} instructions, instruction memory holds {MEMORY_WORDS}",
                self.items.len()
            ),
        );
    }

    /// The word of instruction `index`, 0 when it has none: that is reported.
    fn encode(&self, index: usize, reporter: &mut Reporter) -> u16 {
        let item = self.items[index];
        let op = self.lowered(item.code);
        let word = Instr {
            op,
            side: item.side,
            delay_steps: item.delay_steps,
        }
        .to_word(self.side_count);
        // `Builder::op` reported the operands that do not fit.
        let misfit = word.as_ref().err().filter(|_| op.to_word().is_ok());
        let problems = [
            self.page_problem(index),
            misfit.map(|problem| self.explained(item, problem)),
        ];
        for problem in problems.into_iter().flatten() {
            reporter.report_at(item.statement, problem);
        }
        word.unwrap_or(0)
    }

    fn lowered(&self, code: Code) -> Op {
        match code {
            Code::Op(op) => op,
            Code::Jmp(cond, target) => Op::Jmp {
                cond,
                target: (self.resolve(target) % PAGE_WORDS) as u8,
            },
        }
    }

    fn page_problem(&self, index: usize) -> Option<String> {
        let Code::Jmp(_, target) = self.items[index].code else {
            return None;
        };
        let landing = self.resolve(target);
        if landing / PAGE_WORDS == index / PAGE_WORDS {
            return None;
        }
        Some(format!(
            "jump from {index} to {landing} leaves the 32-word page of the jump; \
             `jmp` reaches only its own page"
        ))
    }

    /// `problem`, or what to write where a jump lacks its side value.
    fn explained(&self, item: Item, problem: &str) -> String {
        let bare = item.side.is_none() && self.side_count > 0;
        if bare && matches!(item.code, Code::Jmp(..)) {
            return "this jump needs a side value: put `#[side(n)]` on the statement or `.side(n)` on its condition".into();
        }
        problem.to_string()
    }
}
