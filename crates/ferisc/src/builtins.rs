//! The builtins of a ferisc program: the instructions, conditions and
//! registers that `#[program]`, `#[fragment]` and `code!` understand.
//!
//! The macros compile these names themselves; the items here exist so that
//! the documentation can be read on hover in an editor, and so that
//! `use ferisc::prelude::*` lets it complete them. They cannot be called
//! outside a program: there they panic.
//!
//! Each entry says what the instruction reads and writes. In short:
//!
//! | Builtin | Reads | Writes |
//! | --- | --- | --- |
//! | [`x = 7`](x), [`y = n`](y) | | `X` or `Y` (`set`) |
//! | [`x = osr`](mov), `pins = y`, `pc = x`, ... | the source register | the destination (`mov`) |
//! | [`set(pins, v)`](set) | | SET pin group, its directions, `X` or `Y` |
//! | [`shift_out(dest, n)`](shift_out) | `OSR`, TX FIFO with autopull | `dest`, `OSR`, `osr_count` |
//! | [`shift_in(source, n)`](shift_in) | `source` | `ISR`, `isr_count`, RX FIFO with autopush |
//! | [`pull()`](pull) | TX FIFO (or `X` without block) | `OSR`, `osr_count` |
//! | [`push()`](push) | `ISR` | RX FIFO, `ISR`, `isr_count` |
//! | [`wait(..)`](wait) | IN pins, a GPIO, an IRQ flag or the shared clock and `Y` | clears the IRQ flag it waited for |
//! | [`irq_set(n)`](irq_set), [`irq_clear(n)`](irq_clear) | | IRQ flag `n` |
//! | [`nop()`](nop) | | |
//! | [`dec(x)`](dec) | `X` or `Y` | `X` or `Y` (decremented) |
//! | `x == 0`, `x != y` | `X`, `Y` | |
//! | [`jmp_pin()`](jmp_pin) | the `jmp` pin, or IRQ flag `jmp_irq` | clears that flag when taken |
//! | [`osr_empty()`](osr_empty) | `osr_count`, `pull_threshold` | |
//!
//! Every instruction can also drive the SIDE pins ([`.side(v)`](Step::side))
//! and wait after itself ([`.delay(n)`](Step::delay)).
#![allow(non_upper_case_globals, unused_variables)]

use crate::Value;

const OUTSIDE: &str = "ferisc builtins only exist inside #[program], #[fragment] and code!";

/// One instruction, or the jump of a condition: what `.side(v)` and
/// `.delay(n)` apply to.
///
/// Both can also be written as attributes, which is how an assignment or a
/// loop takes them: `#[delay(6)] x = 7;`, `#[delay(2)] for _ in 0..=x { .. }`
/// (on a loop, they go to its jump).
#[derive(Debug, Clone, Copy)]
pub struct Step(());

impl Step {
    /// Drives the SIDE pin group with `value` while this instruction runs
    /// (it starts with the instruction and holds through stalls and delay).
    ///
    /// Needs `side_set = n` in the program options; every instruction of such
    /// a program must then give one, as the hardware has no optional
    /// side-set. `value` takes `n` bits. Side-set wins over the instruction's
    /// own write to the same pin. Pins: `side_base` of [`Pins`](crate::config::Pins).
    pub fn side(self, value: impl Value) -> Step {
        unreachable!("{OUTSIDE}")
    }

    /// Waits `steps` more steps after the instruction completes.
    ///
    /// The side/delay field has 5 bits shared with side-set: delays go up to
    /// `31` without side-set, `2^(5 - side_set) - 1` with it. On a jump
    /// (`if jmp_pin().delay(2)`, `#[delay(6)] for ..`) the delay is on the
    /// `jmp` instruction, whether it is taken or not.
    pub fn delay(self, steps: impl Value) -> Step {
        unreachable!("{OUTSIDE}")
    }

    /// [`push()`] only when `isr_count >= push_threshold`; otherwise it does
    /// nothing. Pairs with manual `shift_in` loops instead of autopush.
    pub fn if_full(self) -> Step {
        unreachable!("{OUTSIDE}")
    }

    /// [`pull()`] only when `osr_count >= pull_threshold` (`OSR` used up);
    /// otherwise it does nothing.
    pub fn if_empty(self) -> Step {
        unreachable!("{OUTSIDE}")
    }

    /// [`push()`] or [`pull()`] without stalling. A non-blocking `push` on a
    /// full RX FIFO drops the word (and still clears `ISR`); a non-blocking
    /// `pull` on an empty TX FIFO copies `X` into `OSR`.
    pub fn noblock(self) -> Step {
        unreachable!("{OUTSIDE}")
    }
}

/// A register or a pin group: an operand of an instruction. See the
/// constants of this module ([`x`], [`pins`], [`osr`], ...) for which
/// instructions take each one.
#[derive(Debug, Clone, Copy)]
pub struct Register(());

/// What [`wait`] waits for: [`pin`], [`gpio`] or [`irq`], optionally
/// negated or compared with a level.
#[derive(Debug, Clone, Copy)]
pub struct WaitOn(());

impl std::ops::Not for WaitOn {
    type Output = WaitOn;
    /// `wait(!pin(0))`: wait for 0.
    fn not(self) -> WaitOn {
        unreachable!("{OUTSIDE}")
    }
}

impl WaitOn {
    /// `wait(pin(0) == level)`, as an editor reads it.
    #[doc(hidden)]
    pub fn __level(self, level: impl Value) -> WaitOn {
        unreachable!("{OUTSIDE}")
    }
}

/// A condition the hardware can jump on, for `if`, `while` and the
/// condition at the end of `while { ..; cond } {}`.
///
/// Its `.side(v)` and `.delay(n)` go on the `jmp`. Negating it is free in
/// an `if` (the branches swap) and costs one jump per turn in a loop.
#[derive(Debug, Clone, Copy)]
pub struct Condition(());

impl Condition {
    /// Side-set value of the `jmp` that tests this condition. See [`Step::side`].
    pub fn side(self, value: impl Value) -> Condition {
        unreachable!("{OUTSIDE}")
    }

    /// Delay of the `jmp` that tests this condition, taken or not. See [`Step::delay`].
    pub fn delay(self, steps: impl Value) -> Condition {
        unreachable!("{OUTSIDE}")
    }
}

impl std::ops::Not for Condition {
    type Output = Condition;
    fn not(self) -> Condition {
        unreachable!("{OUTSIDE}")
    }
}

// Instructions -----------------------------------------------------------

/// `out dest, bits`: shifts `bits` (1 to 32) bits out of `OSR` into `dest`.
///
/// - Reads `OSR`, the low bits with `out_right` (the default), the top bits
///   otherwise (`shift(out_right = false)`).
/// - Writes `dest` and shifts `OSR`; adds `bits` to `osr_count`.
/// - With `shift(autopull)`, refills `OSR` from the TX FIFO first once
///   `osr_count >= pull_threshold`, stalling while the FIFO is empty.
///
/// | `dest` | Effect |
/// | --- | --- |
/// | [`pins`] | the OUT pin group (`out_base`, `out_count` pins); with `coder(tx)`, `shift_out(pins, 1)` sends one coded bit |
/// | [`pindirs`] | directions of the OUT group |
/// | [`x`], [`y`] | the register, zero-extended |
/// | [`null`] | discards the bits |
/// | [`pc`] | jumps to the address in the bits |
/// | [`isr`] | `ISR`, and `isr_count = bits` |
///
/// ```
/// # ferisc::code! {
/// shift_out(pins, 1).delay(6);  // one bit on the OUT pin
/// shift_out(x, 32);             // a whole word into X
/// # };
/// ```
pub fn shift_out(dest: Register, bits: impl Value) -> Step {
    unreachable!("{OUTSIDE}")
}

/// `in source, bits`: shifts `bits` (1 to 32) bits of `source` into `ISR`.
///
/// - Writes `ISR`, entering at the top with `in_right` (the default), at
///   the bottom otherwise (`shift(in_right = false)`); adds `bits` to
///   `isr_count` (at most 32).
/// - With `shift(autopush)`, pushes `ISR` to the RX FIFO once `isr_count`
///   reaches `push_threshold`, stalling first if the FIFO is full.
///
/// | `source` | Bits |
/// | --- | --- |
/// | [`pins`] | the IN pins from `in_base` (all 16, rotated); with `coder(rx)`, `shift_in(pins, 1)` receives one decoded bit |
/// | [`x`], [`y`], [`isr`], [`osr`] | the low bits of the register |
/// | [`null`] | zeros |
///
/// ```
/// # ferisc::code! {
/// shift_in(pins, 1);   // sample the first IN pin
/// shift_in(null, 8);   // eight zeros
/// # };
/// ```
pub fn shift_in(source: Register, bits: impl Value) -> Step {
    unreachable!("{OUTSIDE}")
}

/// `set dest, value`: writes a build-time `value` (0 to 31).
///
/// | `dest` | Effect |
/// | --- | --- |
/// | [`pins`] | the SET pin group (`set_base`, `set_count` pins) |
/// | [`pindirs`] | directions of the SET group: 1 drives, 0 releases |
/// | [`x`], [`y`] | the register; `x = 7` is the shorter spelling |
///
/// The SET group is not the OUT group: `set(pins, 1)` and `pins = x` can
/// drive different pins. With a line coder, `set(pins, v)` writes a raw
/// level and restarts the stuffing run.
pub fn set(dest: Register, value: impl Value) -> Step {
    unreachable!("{OUTSIDE}")
}

/// `pull`: loads `OSR` from the TX FIFO and sets `osr_count` to 0.
///
/// Stalls while the TX FIFO is empty. With [`.noblock()`](Step::noblock),
/// an empty FIFO loads `X` instead; with [`.if_empty()`](Step::if_empty), it
/// only pulls once `OSR` is used up. Not needed with `shift(autopull)`.
pub fn pull() -> Step {
    unreachable!("{OUTSIDE}")
}

/// `push`: moves `ISR` to the RX FIFO, then clears `ISR` and `isr_count`.
///
/// Stalls while the RX FIFO is full. With [`.noblock()`](Step::noblock), a
/// full FIFO drops the word; with [`.if_full()`](Step::if_full), it only
/// pushes once `isr_count >= push_threshold`. Not needed with
/// `shift(autopush)`.
pub fn push() -> Step {
    unreachable!("{OUTSIDE}")
}

/// `wait polarity, source, index`: stalls until [`pin`], [`gpio`] or
/// [`irq`] has a level.
///
/// - `wait(pin(0))`, `wait(pin(0) == 1)`: wait for 1.
/// - `wait(!pin(0))`, `wait(pin(0) == 0)`: wait for 0.
///
/// Waiting for an IRQ flag to be 1 clears it when the wait completes. With
/// `coder(rx, resync)`, the edge that ends a `wait` on the first IN pin also
/// sets the first sample point.
///
/// With the program option [`wait_timeout`](options::wait_timeout), X
/// bounds the wait: it counts down once per step without the condition, and
/// the wait gives up once X is 0 (the condition is then ignored and an IRQ
/// flag stays set), so `if x == 0 { .. }` right after it handles a timeout.
pub fn wait(on: WaitOn) -> Step {
    unreachable!("{OUTSIDE}")
}

/// `irq flag`: sets IRQ flag `flag` (0 to 7), shared by all state machines
/// and the host (`IRQ` register). Does not wait for it to be cleared.
///
/// Flags `4 + n` are also the line error flags of state machine `n`'s coder.
pub fn irq_set(flag: impl Value) -> Step {
    unreachable!("{OUTSIDE}")
}

/// `irq clear flag`: clears IRQ flag `flag` (0 to 7).
pub fn irq_clear(flag: impl Value) -> Step {
    unreachable!("{OUTSIDE}")
}

/// Does nothing for one step (`mov y, y`): a place for a side-set value
/// or a delay.
pub fn nop() -> Step {
    unreachable!("{OUTSIDE}")
}

/// Not an instruction: the next instruction goes at `address`, counted from
/// the start of the program. The gap is filled with `nop`s, once the
/// program is otherwise final, so the address holds whatever the code
/// before it becomes; building fails if that code already reaches past it.
///
/// Use it to put a jump table where a computed jump (`pc = isr`,
/// `shift_out(pc, n)`) expects it, or to start code on a new 32-word page:
/// `jmp` only reaches its own page, but running off the end of a page goes
/// on into the next one. A program with a computed jump cannot be
/// [`relocated_by_words`](crate::Program::relocated_by_words).
pub fn place(address: impl Value) -> Step {
    unreachable!("{OUTSIDE}")
}

/// `mov`, written as an assignment between registers: `dest = source`,
/// `dest = !source` (bitwise not), `dest = reverse(source)`.
///
/// | Destination | Effect |
/// | --- | --- |
/// | [`x`], [`y`] | the register |
/// | [`pins`] | the OUT pin group |
/// | [`pc`] | jumps to the address |
/// | [`isr`] | `ISR`, and `isr_count = 0` |
/// | [`osr`] | `OSR`, and `osr_count = 0` |
/// | [`crc`] | the line coder's CRC register |
///
/// Sources: [`x`], [`y`], [`isr`], [`osr`], [`pins`] (IN pins), [`null`]
/// (zero), [`crc`], [`status`], [`time`]. An assignment of a build-time value, `x = 7`,
/// is a `set` instead, and only `x` and `y` take one.
///
/// This item is only documentation: write the assignment.
pub fn mov() {
    unreachable!("{OUTSIDE}")
}

/// The bits of `register` in reverse order, as a `mov` source:
/// `osr = reverse(x)`.
pub fn reverse(register: Register) -> Register {
    unreachable!("{OUTSIDE}")
}

// Wait sources -----------------------------------------------------------

/// IN pin `index`: GPIO `(in_base + index) mod 16`. For [`wait`].
pub fn pin(index: impl Value) -> WaitOn {
    unreachable!("{OUTSIDE}")
}

/// GPIO `index` (0 to 15), whatever the IN group. For [`wait`].
pub fn gpio(index: impl Value) -> WaitOn {
    unreachable!("{OUTSIDE}")
}

/// IRQ flag `flag` (0 to 7). For [`wait`]: `wait(irq(2))` waits for the flag
/// and clears it. To set or clear a flag, see [`irq_set`] and [`irq_clear`].
pub fn irq(flag: impl Value) -> WaitOn {
    unreachable!("{OUTSIDE}")
}

/// The shared clock has reached the deadline in [`y`]. For [`wait`]:
/// `wait(deadline())`, without `!` or a level.
///
/// With `CLKDIV` 0 the wait completes in the very cycle where [`time`]
/// equals `Y` (with a divider, on the first step from then on). A deadline
/// can be up to 2^31 cycles ahead (35 s at 60 MHz). If the wait
/// completes a step or more after it, for any reason (the program came late,
/// the host stopped the state machine or used its memory), the late flag of
/// the state machine is set, `FDEBUG[4 + sm]`. The option
/// [`wait_timeout`](options::wait_timeout) applies to this wait too.
pub fn deadline() -> WaitOn {
    unreachable!("{OUTSIDE}")
}

// Conditions -------------------------------------------------------------

/// `jmp x--` / `jmp y--`: true when the register is not 0, and then
/// decrements it. A register of 0 stays 0 (it does not wrap to all ones).
///
/// `for _ in 0..=x { .. }` is the usual way to use it: the body runs `x + 1`
/// times. `if dec(x) {}` just decrements a register that is not 0.
pub fn dec(register: Register) -> Condition {
    unreachable!("{OUTSIDE}")
}

/// `jmp pin`: true when the `jmp` pin is 1 (GPIO `jmp_pin` of
/// [`Pins`](crate::config::Pins)).
///
/// With the program option `jmp_irq = n` it tests IRQ flag `n` instead, and
/// a taken jump clears it: a way to poll an event, such as the line error
/// flag `4 + sm` of the coder, at a moment the program chooses.
pub fn jmp_pin() -> Condition {
    unreachable!("{OUTSIDE}")
}

/// True when `OSR` is used up: `osr_count >= pull_threshold`. The hardware
/// tests the opposite (`jmp !osre`), so `!osr_empty()` is the cheap one in a
/// loop.
pub fn osr_empty() -> Condition {
    unreachable!("{OUTSIDE}")
}

// Registers --------------------------------------------------------------

/// Scratch register `X`, 32 bits.
///
/// Takes a build-time value 0 to 31 (`x = 7`, a `set`), another register
/// (`x = osr`, a `mov`), or bits from `OSR` (`shift_out(x, n)`). Tested by
/// `x == 0`, `x != y`, [`dec(x)`](dec); `for _ in 0..=x` loops `x + 1` times.
/// [`pull().noblock()`](Step::noblock) copies it into `OSR` when the TX FIFO
/// is empty.
pub const x: Register = Register(());

/// Scratch register `Y`, 32 bits. Same uses as [`x`].
pub const y: Register = Register(());

/// A pin group, which one depends on the instruction:
///
/// | Use | Group |
/// | --- | --- |
/// | [`set(pins, v)`](set) | SET (`set_base`, `set_count` pins) |
/// | [`shift_out(pins, n)`](shift_out), `pins = x` | OUT (`out_base`, `out_count` pins) |
/// | [`shift_in(pins, n)`](shift_in), `x = pins`, [`wait(pin(n))`](pin) | IN (`in_base`, 16 pins) |
///
/// The bases come from the host ([`Pins`](crate::config::Pins)), the counts
/// from the program options. The SIDE group is driven with `.side(v)`.
pub const pins: Register = Register(());

/// Directions of a pin group, 1 drives and 0 releases: the SET group with
/// [`set(pindirs, v)`](set), the OUT group with
/// [`shift_out(pindirs, n)`](shift_out). Only GPIO 0 to 7 have directions.
pub const pindirs: Register = Register(());

/// The program counter, as a destination: `pc = x` or
/// [`shift_out(pc, n)`](shift_out) jumps to a computed address.
pub const pc: Register = Register(());

/// Input shift register `ISR`, 32 bits: filled by [`shift_in`], emptied into
/// the RX FIFO by [`push`] or autopush. `isr = x` also clears `isr_count`.
pub const isr: Register = Register(());

/// Output shift register `OSR`, 32 bits: filled from the TX FIFO by [`pull`]
/// or autopull, emptied by [`shift_out`]. `osr = x` also clears `osr_count`.
pub const osr: Register = Register(());

/// Zero as a source (`isr = null`, `shift_in(null, n)`), nowhere as a
/// destination (`shift_out(null, n)` drops bits).
pub const null: Register = Register(());

/// The line coder's CRC register: `crc = null` seeds it, `osr = crc` sends
/// it. As wide as its polynomial, at the top of the word.
pub const crc: Register = Register(());

/// Status, as a `mov` source: all ones while the TX FIFO is empty, zero
/// otherwise. `y = status; if y == 0 { .. }` tests for queued data.
pub const status: Register = Register(());

/// The clock shared by the four state machines, as a `mov` source: system
/// clock cycles since reset, modulo 2^32, whatever `CLKDIV`. `isr = time`
/// stamps an event; `y = time` is a base for a deadline. No `!` or `reverse`.
pub const time: Register = Register(());

/// The options of `#[program(...)]`, or statements at the start of
/// `code!`. They set [`Program::side_count`](crate::Program::side_count)
/// and [`Program::config`](crate::Program::config).
pub mod options {
    use crate::config::{Coder, Shift};

    /// `side_set = n`: side-set bits on every instruction, 0 to 5 (`PINCTRL`).
    /// Every instruction must then have a `.side(v)`, and the delay field
    /// keeps `5 - n` bits.
    pub const side_set: u8 = 0;
    /// `out_count = n`: pins in the OUT group, 0 to 16 (`PINCTRL`).
    pub const out_count: u8 = 0;
    /// `set_count = n`: pins in the SET group, 0 to 5 (`PINCTRL`).
    pub const set_count: u8 = 0;
    /// `jmp_irq = n`: [`jmp_pin()`](super::jmp_pin) tests IRQ flag `n` (0 to 7)
    /// instead of a GPIO, and a taken jump clears it (`EXECCTRL`).
    pub const jmp_irq: Option<u8> = None;
    /// `wait_timeout` (a flag, or `wait_timeout = b`): X bounds every
    /// [`wait`](super::wait) (`EXECCTRL[21]`). Each step without the
    /// condition counts X down, and the wait gives up once X is 0, so
    /// `x == 0` right after it means a timeout.
    pub const wait_timeout: bool = false;
    /// `shift(..)`: how the shift registers work (`SHIFTCTRL`), from the
    /// reset value: `autopush`, `autopull`, `in_right`, `out_right` (flags,
    /// `name = false` to clear), `push_threshold = n`, `pull_threshold = n`,
    /// `tx_link = n`. With `tx_link` the TX FIFO is fed by the RX FIFO of
    /// state machine `n` (0 to 3, its own included) instead of the host.
    /// `shift = value` takes a whole [`Shift`].
    pub const shift: Option<Shift> = None;
    /// `coder(..)`: the line coder (`CODECTRL`, `CRCPOLY`), off by default: `tx`, `rx`,
    /// `nrzi`, `stuff_ones`, `resync`, `manchester`, `crc32` (flags),
    /// `stuff_len = n`, `bit_steps = n`, `crc_poly = p`, `crc_poly32 = p`
    /// (the polynomial of `crc32`, IEEE 802.3 when left out). `coder = value`
    /// takes a whole [`Coder`].
    pub const coder: Option<Coder> = None;
    /// `timing(steps = [..], after_wait = [..], data_dependent, computed_jump)`:
    /// the program's timing contract ([`crate::timing::Contract`]), written
    /// with the function's parameters (each integer or `bool` parameter is
    /// a `u32` there). `steps` are the step counts allowed between two
    /// events (pin writes, side-set changes, input samples) on any path,
    /// `after_wait` those from the end of a `wait` to the next event;
    /// `data_dependent` allows delay loops counted by X or Y, and
    /// `computed_jump` jumps through `pc`. The program is walked against
    /// the contract when it is compiled, for every parameter value its
    /// `assert!`s accept (a late path is then a compile error on its
    /// statements), and again each time it is built (a panic).
    pub const timing: Option<crate::timing::Contract> = None;
}
