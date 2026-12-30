# Writing ferisc programs in Rust

ferisc programs are Rust functions. `#[ferisc::program]` turns a function
into one that returns the assembled [`Program`](crate::Program): machine
code, wrap addresses, side-set width and the state machine setup, ready to
load. There is no separate assembly file, and no string to parse.

```rust
use ferisc::prelude::*;

/// 8N1 UART transmitter, 8 steps per bit.
#[program(out_count = 1, set_count = 1)]
fn uart_tx() {
    loop {
        pull();                          // wait for a byte from the host
        set(pins, 0).delay(6);           // start bit
        x = 7;
        for _ in 0..=x {                 // 8 data bits, least significant first
            shift_out(pins, 1).delay(6);
        }
        set(pins, 1).delay(6);           // stop bit
    }
}

let program = uart_tx();
assert_eq!(program.len(), 6);
print!("{program}"); // the assembler listing
```

The idea comes from [CubeCL](https://github.com/tracel-ai/cubecl), where a
`#[cube]` function is Rust that compiles to a GPU kernel. Here it compiles
to the instruction set of [isa.md](isa.md), and the split
is the same:

- What names a **register** or an **instruction** runs on the chip.
- Everything else is ordinary Rust, evaluated **while the program is built**:
  function parameters, `let`, arithmetic, `if`, `match`, `for`.

## Editor support

Start a module of programs with `use ferisc::prelude::*;`. It brings the
macros and the builtin instructions in scope, so an editor with
rust-analyzer completes `shift_out`, `pull`, `.delay` and the others inside
a program. Hovering a builtin, a register (`x`, `pins`, `osr`, ...), a
method (`.side`, `.noblock`, ...) or a program option (`out_count`,
`autopull`, ...) shows its documentation, with the registers and pins it
reads and writes; "go to definition" opens it in
[`ferisc::builtins`](crate::builtins), which is the reference for every
builtin. Registers are not in the prelude, so that the rest of the module
can still name a variable `x`; they are documented on hover all the same.

While the arguments of a builtin or a `#[fragment]` call are typed, the
editor shows its parameters (`shift_out(dest, bits)`, `clock_bit(hold)`).
A statement the macros reject is reported on that statement alone: the rest
of the function keeps its hover and completion, and every error shows at
once. After changing the macros themselves, run rust-analyzer's "Rebuild
proc macros and build scripts" command: until then the editor keeps
expanding programs with the old ones.

## Writing a program, step by step

A program definition has four parts:

```rust
use ferisc::prelude::*;

/// 1. Documentation: what the program does, which pins are which, what the
///    host writes to the TX FIFO and reads from the RX FIFO.
#[program(
    // 2. Options: what the state machine must be set up with (see
    //    "State machine setup" below). Pin group sizes, shift directions,
    //    autopull/autopush, the line coder.
    out_count = 1,
    shift(autopull, out_right = false),
)]
// 3. Parameters: build-time values. Any Rust type, used in delays, counts,
//    `if`/`match` decided at build time, option values.
fn bits_out(steps_per_bit: u8) {
    // Build-time Rust: checks and computed constants.
    assert!(steps_per_bit >= 1, "at least one step per bit");
    let hold = steps_per_bit - 1;
    // 4. Body: the instructions. A final `loop` is free (hardware wrap).
    loop {
        shift_out(pins, 1).delay(hold); // autopull refills OSR from the TX FIFO
    }
}

let program = bits_out(4);
assert_eq!(program.config.out_count, 1);
assert_eq!(program.len(), 1);
```

Then the host side: [`Program::registers`](crate::Program::registers) adds
the board's pin numbers and the clock divider and gives the control register
values; the instructions go to the state machine's program memory.

To write the body, think in terms of the state machine's registers:

| Register | What it is | Filled by | Used by |
| --- | --- | --- | --- |
| [`x`](crate::builtins::x), [`y`](crate::builtins::y) | 32-bit scratch, loop counters | `x = 7`, `x = osr`, `shift_out(x, n)` | `for _ in 0..=x`, `x == 0`, `x != y`, `dec(x)` |
| [`osr`](crate::builtins::osr) | output shift register | `pull()`, autopull, `osr = x` | `shift_out(dest, n)` |
| [`isr`](crate::builtins::isr) | input shift register | `shift_in(source, n)`, `isr = x` | `push()`, autopush, `x = isr` |
| [`pins`](crate::builtins::pins) | a pin group | | `set(pins, v)`: SET; `shift_out(pins, n)`, `pins = x`: OUT; `shift_in(pins, n)`, `x = pins`, `wait(pin(n))`: IN |
| [`pindirs`](crate::builtins::pindirs) | pin directions | | `set(pindirs, v)`: SET group; `shift_out(pindirs, n)`: OUT group |
| [`pc`](crate::builtins::pc) | program counter | `pc = x`, `shift_out(pc, n)`: computed jump | |
| [`null`](crate::builtins::null) | zero / nowhere | | `isr = null`, `shift_in(null, n)`, `shift_out(null, n)` |
| [`crc`](crate::builtins::crc) | line coder CRC | `crc = null` (seed), coded bits | `osr = crc`, `x = crc` |
| [`status`](crate::builtins::status) | all ones while the TX FIFO is empty | | `y = status` |
| [`time`](crate::builtins::time) | the clock shared by the four state machines, in system clock cycles | | `isr = time` (a timestamp), `y = time` (a base for a deadline) |

Data flows one way: host → TX FIFO → `OSR` → pins (or `X`, `Y`, ...), and
pins → `ISR` → RX FIFO → host. Every instruction takes one step, plus its
delay, plus any stall (a FIFO that is empty or full, a `wait`).

Ready-made programs live in `ferisc::programs`, one module per protocol:
`programs::uart::tx(8)`, `programs::spi::master(3, 2, 8)`; they are worked
examples of all of the above.

## Instructions

`x`, `y`, `pins`, `pindirs`, `pc`, `isr`, `osr`, `null`, `crc`, `status` and `time` are the
registers. They cannot be used as names for anything else.

| Rust | Instruction | Reads | Writes |
| --- | --- | --- | --- |
| `x = 7;` `y = n;` | `set x, 7`: a build-time value from 0 to 31 | | `X` / `Y` |
| `set(pins, 1);` `set(pindirs, 1);` | `set` | | SET pins / directions |
| `x = osr;` `pins = y;` `pc = x;` | `mov` (`pins` is OUT as a destination, IN as a source) | source | destination |
| `x = !osr;` `x = reverse(osr);` | `mov x, ~osr`, `mov x, ::osr` | source | destination |
| `shift_out(pins, 8);` | `out pins, 8` | `OSR` (TX FIFO with autopull) | OUT pins, `OSR` |
| `shift_in(pins, 1);` | `in pins, 1` | IN pins | `ISR` (RX FIFO with autopush) |
| `pull();` | `pull` (blocking) | TX FIFO | `OSR` |
| `push();` | `push` (blocking) | `ISR` | RX FIFO, clears `ISR` |
| `pull().if_empty();` `push().if_full();` | only past the threshold | | |
| `pull().noblock();` `push().noblock();` | do not stall | | |
| `wait(pin(0) == 0);` | `wait 0 pin 0`; also `gpio(n)` and `irq(n)` | IN pin, GPIO, IRQ flag | clears a waited IRQ flag |
| `wait(irq(1));` `wait(!pin(2));` | wait for 1, wait for 0 | | |
| `wait(deadline());` | `wait 1 time 0` | the shared clock and `Y` | the late flag `FDEBUG[4 + sm]` if it completes a step or more after `Y` |
| `irq_set(4);` `irq_clear(4);` | `irq 4`, `irq clear 4` | | IRQ flag |
| `nop();` | `mov y, y` | | |
| `place(32);` | no instruction: the next one goes at address 32 (see "Placing code") | | |

The names pair up: `shift_out`/`shift_in` move bits out of `OSR` and into
`ISR`, `pull`/`push` fill `OSR` and empty `ISR`, `irq_set`/`irq_clear`
change a flag that `irq(n)` names in `wait`. Each one is documented in
[`ferisc::builtins`](crate::builtins). The old spellings `out`, `in_` and
`irq(n);` give a compile error that names the new one.

Side-set and delay follow the instruction: `shift_out(pins, 1).side(0).delay(3);`.
They can also be written as attributes, which is how an assignment or a loop
takes them:

```rust
# let program = ferisc::code! {
#[delay(10)]
x = 7;
# };
# assert_eq!(program.to_string().trim(), ".wrap_target\n    set x, 7 [10]\n.wrap");
```

A program with `side_set = n` must give every instruction a side value, as
the hardware has no optional side-set.

## Control flow

A function body runs forever: after its last instruction the state machine
wraps to its first one. Each construct costs the jumps listed here and
nothing else, so timing can be counted from the source.

| Rust | Lowered to |
| --- | --- |
| `loop { .. }` | body, `jmp top`. Free when it ends the program: it becomes the hardware wrap |
| `for _ in 0..=x { .. }` | body, `jmp x-- top`. Runs `x + 1` times; also with `y` |
| `while cond { .. }` | `jmp check`, body, `check: jmp cond top` |
| `while { ..; cond } {}` | body, `jmp cond top`: the test comes after the body |
| `if cond { a } else { b }` | `jmp cond then`, b, `jmp end`, `then:` a, `end:` |
| `if cond { break; }` | `jmp cond end` (also `continue` and `return`) |
| `break;` `continue;` | `jmp`, with Rust loop labels: `break 'frame;` |
| `return;` | `jmp` to the end of the function, so the program starts over |
| `loop {}` | `jmp` to itself: stop here |

Conditions are the ones the hardware has, and their negations:

| Rust | Jump condition |
| --- | --- |
| `x == 0`, `y == 0` | `!x`, `!y` |
| `x != y` | `x!=y` |
| `dec(x)`, `dec(y)` | `x--`, `y--`: true when the register is not 0, and then decrements it (0 stays 0) |
| `jmp_pin()` | `pin` |
| `!osr_empty()` | `!osre` |

A negated condition (`x != 0`, `x == y`, `!jmp_pin()`, `osr_empty()`) swaps
the two branches of an `if`, at no cost. In a loop it costs one more jump
per iteration, since the hardware can only jump when the condition holds.

A jump takes its side-set and delay from its condition,
`if jmp_pin().delay(2) { .. }`, or from attributes on the loop:
`#[delay(6)] for _ in 0..=x { .. }` delays the `jmp x--`.

Two clean-ups run when the program is built. A jump that lands on an
unconditional jump goes straight to its destination, and a jump added by a
construct is dropped when it would only reach the next instruction. So
`if x != 0 { a }` is a single `jmp !x` over `a`, while `if x == 0 { a }`
needs a second jump to skip `a`. Printing a [`Program`](crate::Program)
shows the result.

## Build-time Rust

Anything that does not touch a register is left to Rust:

```rust
use ferisc::prelude::*;

/// One clock pulse with a data bit; `hold` extra steps per phase.
#[fragment]
fn clock_bit(hold: u8) {
    shift_out(pins, 1).side(0).delay(hold);
    nop().side(1).delay(hold);
}

#[program(side_set = 1)]
fn burst(bits: usize, slow: bool) {
    assert!(bits <= 8, "burst: at most 8 bits");
    let hold = if slow { 3 } else { 0 };
    pull().side(0);
    for _ in 0..bits {       // unrolled: `bits` copies of the fragment
        clock_bit(hold);
    }
    if slow {                // decided now: no jump
        irq_set(0).side(0);
    }
}

assert_eq!(burst(4, false).len(), 9);
assert_eq!(burst(2, true).len(), 6);
```

- A `for` over anything but `0..=x` or `0..=y` is unrolled.
- An `if` or `while` whose condition names no register, and any `match`, is
  decided while building.
- `#[fragment]` functions are inlined where they are called, like `#[cube]`
  functions in CubeCL. A call to a function that is not an instruction is a
  fragment call.
- Macros such as `assert!` pass through.

## Placing code

`jmp` only reaches the 32-word page it sits in, while `pc = x` (`mov pc`)
and `shift_out(pc, n)` (`out pc`) jump to any address computed at run
time. `place(address)` puts the next instruction at that address,
counted from the start of the program, and fills the gap with `nop`s:

```rust
use ferisc::prelude::*;

/// Jumps through a table at address 32, indexed by two input pins.
#[program]
fn dispatch() {
    place(32);
    'three: {
        'other: {
            for entry in 0..4 {
                if entry == 3 { break 'three; } else { break 'other; }
            }
        }
        irq_set(0); // pins 0, 1 and 2
    }
    // ISR = 32 + the pins (8 << 2 = 32), then jump through the table.
    x = 8;
    isr = x;
    shift_in(pins, 2);
    pc = isr;
}

let program = dispatch();
assert_eq!(program.len(), 41);
```

The padding is added once the program is otherwise final, after the
clean-ups of the control flow, so the address holds whatever comes after
`place` and the table cannot drift. Building fails if the code before
already reaches past the address. Running off the end of a page goes on
into the next one, so `place(32)` also starts code on page 1 after
set-up code on page 0, as `programs::quadrature::counter` does.
[`Program::relocated_by_words`](crate::Program::relocated_by_words) refuses a program with
`mov pc` or `out pc`: the addresses it computes assume where it was built.

Mistakes in the shape of the program (an unknown register, a condition the
hardware does not have) are compile errors. Values are checked when the
program is built: a delay that does not fit, a `set` value above 31, a
program longer than the 256 words of a state machine's instruction memory,
or a jump that would leave its 32-word page (`jmp` encodes the address
within the page of the jump).

`#[program]` also builds the program while it is compiled, as far as the
function body decides it on its own, and reports these mistakes as compile
errors at the statement. Here the `while` body takes 40 words and its
`jmp x--` would have to reach the previous page:

```rust,compile_fail
use ferisc::prelude::*;

#[program]
fn too_long() {
    loop {
        x = 3;
        while dec(x) {
            for _ in 0..40 {
                nop();
            }
        }
    }
}
```

The macro sees the definition of the function, never its calls, so a
parameter has no value yet. When parameters only fill operands (a delay, a
side value, a `set` value) they move no instruction, and the layout is still
checked:

```rust,compile_fail
use ferisc::prelude::*;

#[program(side_set = 1)]
fn too_long(count: u8, delay: u8) {
    loop {
        set(x, count).side(0);
        while dec(x).side(0) {
            for _ in 0..40 {
                nop().side(1).delay(delay);
            }
        }
    }
}
```

```rust,compile_fail
use ferisc::prelude::*;

#[program]
fn too_big() {
    const N: u8 = 40;
    set(x, N);
}
```

A value given at the call is only checked when the function runs:
`uart::tx(1)` compiles, then panics on the `assert!` of `uart::tx`, and an
out-of-range delay passed as an argument panics with the offending
statement. So does a layout that depends on a parameter (a loop count, an
`if`, `place`, the delay of a jump), on a constant or a fragment from
another file; and everything in `code!`, which is built where it is
written. The `const`s and `#[fragment]`s of the program's own file are
followed.

## Timing contracts

A program can say how far apart its pin events must be:
`timing(steps = [..])` lists the step counts allowed between two events
(an output or pin-direction write, a side-set change, an input sample), as
expressions of the parameters, which are `u32` there. The macro builds the
program for each parameter value its `assert!`s accept (the values a
`(a..=b).contains(&p)`, `[..].contains(&p)` or `p <= n` names, else a
range; at most 1,024 sets), walks every path of each one with
[`Timing::from_program`](crate::timing::Timing::from_program), and a path whose events are
too close or too far apart is a compile error at the statement where it
ends. Here the data bits are one step late:

```rust,compile_fail
use ferisc::prelude::*;

#[program(out_count = 1, set_count = 1, timing(steps = [steps_per_bit]))]
fn tx(steps_per_bit: u8) {
    assert!((2..=33).contains(&steps_per_bit));
    let hold = steps_per_bit - 2;
    loop {
        pull();
        set(pins, 0).delay(hold);
        x = 7;
        for _ in 0..=x {
            shift_out(pins, 1).delay(hold + 1);
        }
        set(pins, 1).delay(hold);
    }
}
```

```text
error: ferisc program `tx` breaks its timing contract with steps_per_bit = 2:
       3 steps between events, which the contract does not allow, from
       `shift_out(pins, 1).delay(hold + 1)` to `shift_out(pins, 1).delay(hold + 1)`
       (steps = [2], after_wait = [])
```

The other fields: `after_wait = [..]`, the steps allowed from the end of a
`wait` to the next event (a sample point after an edge); `data_dependent`,
when a gap counted by X or Y is part of the protocol; `computed_jump`, when
the program jumps through `pc` (a jump table). Every build checks the
contract again, with the values given, so a program the macro could not
build on its own (a parameter of another type, a value from a function)
panics when built with values that break it. All the programs of
`ferisc::programs` declare theirs.

## State machine setup

A program also says how its state machine must be set up, with options of
`#[program(...)]`, or statements at the start of `code!`. They end up in
[`Program::config`](crate::Program::config):

| Option | Register | Meaning |
| --- | --- | --- |
| `side_set = n` | `PINCTRL` | side-set bits on every instruction, 0 to 5 |
| `out_count = n` | `PINCTRL` | pins in the OUT group, 0 to 16 |
| `set_count = n` | `PINCTRL` | pins in the SET group, 0 to 5 |
| `jmp_irq = n` | `EXECCTRL` | `jmp pin` tests IRQ flag `n` (0 to 7) instead of a GPIO, and a taken jump clears it |
| `wait_timeout` | `EXECCTRL` | a stalled `wait` counts X down once per step and gives up when X is 0 (see below) |
| `shift(..)` | `SHIFTCTRL` | `autopush`, `autopull`, `in_right`, `out_right`, `push_threshold = n`, `pull_threshold = n`, `tx_link = n` (the TX FIFO is fed by the RX FIFO of state machine `n`, not the host) |
| `coder(..)` | `CODECTRL`, `CRCPOLY` | the line coder: `tx`, `rx`, `nrzi`, `stuff_ones`, `resync`, `manchester`, `crc32`, `stuff_len = n`, `bit_steps = n`, `crc_poly = p`, `crc_poly32 = p` |

With `wait_timeout`, X is the time limit of every `wait`: each step the
condition is not met counts X down, and the wait ends without it once X is
0. A wait that sees its condition leaves X above 0, so `x == 0` right after
it means a timeout. X set to `n` gives up after `n` steps of waiting, on
step `n + 1`, and X at 0 ends a `wait` at once. On the step it gives up,
the condition is ignored and an IRQ flag is not cleared, so the next wait
still sees it.

```rust
use ferisc::program;

/// Echoes IRQ 2 events as 1 and timeouts of 30 steps as 0.
#[program(wait_timeout)]
pub fn watchdog() {
    loop {
        x = 30;
        wait(irq(2));
        if x == 0 {
            isr = null;
        } else {
            isr = !null;
        }
        push();
    }
}
```

`shift(..)` and `coder(..)` start from the reset values (both directions
right, thresholds 32, coder off), and a bare name sets a flag;
`shift = value` and `coder = value` take a whole
[`Shift`](crate::config::Shift) or [`Coder`](crate::config::Coder) instead.
Values are build-time Rust, so they can use the function's parameters:

```rust
use ferisc::prelude::*;

/// Bit-stuffed frames: a zero after five ones, CRC-16 0x1021.
#[program(
    out_count = 1,
    set_count = 1,
    shift(autopull),
    coder(tx, stuff_ones, stuff_len = 5, bit_steps = steps, crc_poly = 0x1021),
)]
fn framer(steps: u8) {
    loop {
        shift_out(pins, 1);
    }
}

assert_eq!(framer(4).config.coder.to_codectrl(), 0x0359);
assert_eq!(framer(4).config.coder.to_crcpoly(), 0x1021_0000);
```

The host adds what depends on the board: the first GPIO of each pin group
and the `jmp pin` ([`Pins`](crate::config::Pins)), and the clock divider.
[`Program::registers`](crate::Program::registers) then gives the values of
`CLKDIV`, `EXECCTRL`, `SHIFTCTRL`, `PINCTRL`, `CODECTRL` and `CRCPOLY`:

```rust
use ferisc::config::Pins;

let program = ferisc::programs::uart::tx(8);
let registers = program.registers(5, Pins { out_base: 8, set_base: 8, ..Pins::default() });
assert_eq!(registers.pinctrl, 8 | 1 << 4 | 8 << 9 | 1 << 13);
```

[`Program::registers_at`](crate::Program::registers_at) takes a step rate
instead and computes `CLKDIV` with its fractional part, so a rate that is
not a whole fraction of the clock still comes out right on average (steps
are then one clock apart at most from the ideal):

```rust
use ferisc::config::Pins;
use ferisc::programs::{i2s, uart};

let pins = Pins { out_base: 8, set_base: 8, ..Pins::default() };
let serial = uart::tx(8).registers_at(60_000_000, uart::step_hz(115_200, 8), pins);
assert_eq!(serial.clkdiv, 0x001B_0040); // 65 + 27/256 clocks a step
let audio = i2s::tx(16).registers_at(60_000_000, i2s::step_hz(48_000, 16), pins);
assert_eq!(audio.clkdiv, 0x0088_0012); // exactly 19.53125 clocks a step
```

## Without a function

`code!` builds a program in place and `instr!` encodes one instruction, for
the `EXEC` register:

```rust
use ferisc::{code, instr};

let echo = code! {
    pull();
    isr = osr;
    push();
};
assert_eq!(echo.len(), 3);
assert_eq!(instr!(set(pins, 1)), 0xE001);

let clocked = code! {
    side_set = 1;
    shift(autopull);
    nop().side(1);
};
assert_eq!(clocked.side_count, 1);
assert!(clocked.config.shift.autopull);
```

[`Program::relocated_by_words`](crate::Program::relocated_by_words) moves a program to another
address so that several can share one instruction memory; it panics if a jump
would end up in another page than its target.

The macros expand to calls on [`Builder`](crate::Builder), which can be used
directly when a program is easier to generate than to write. The text
assembler is still there as `ferisc::asm::Listing`.
