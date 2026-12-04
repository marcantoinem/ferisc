# Writing ferisc programs in Rust

ferisc programs are Rust functions. `#[ferisc::program]` turns a function
into one that returns the assembled [`Program`](crate::Program): machine
code, wrap addresses and side-set width, ready to load. There is no separate
assembly file, and no string to parse.

```rust
use ferisc::program;

/// 8N1 UART transmitter, 8 steps per bit.
#[program(out_count = 1, set_count = 1)]
fn uart_tx() {
    loop {
        pull();                    // wait for a byte from the host
        set(pins, 0).delay(6);     // start bit
        x = 7;
        for _ in 0..=x {           // 8 data bits, least significant first
            out(pins, 1).delay(6);
        }
        set(pins, 1).delay(6);     // stop bit
    }
}

let program = uart_tx();
assert_eq!(program.len(), 6);
print!("{program}"); // the assembler listing
```

The idea comes from [CubeCL](https://github.com/tracel-ai/cubecl), where a
`#[cube]` function is Rust that compiles to a GPU kernel. Here it compiles
to the instruction set of [architecture.md](architecture.md), and the split
is the same:

- What names a **register** or an **instruction** runs on the chip.
- Everything else is ordinary Rust, evaluated **while the program is built**:
  function parameters, `let`, arithmetic, `if`, `match`, `for`.

So a program can take parameters, and one function covers a family of
programs:

```rust
use ferisc::program;

#[program(side_set = 1)]
fn spi_master(half_period: u8) {
    loop {
        out(pins, 1).side(0).delay(half_period - 1);
        in_(pins, 1).side(1).delay(half_period - 1);
    }
}

assert_ne!(spi_master(1).instructions, spi_master(4).instructions);
```

Ready-made programs live in `ferisc::programs`, one module per protocol:
`programs::uart::tx(8)`, `programs::spi::master(3, 2, 8)`.

## Instructions

`x`, `y`, `pins`, `pindirs`, `pc`, `isr`, `osr`, `null`, `crc` and `status` are the
registers. They cannot be used as names for anything else.

| Rust | Instruction |
| --- | --- |
| `x = 7;` `y = n;` | `set x, 7`: a build-time value from 0 to 31 |
| `set(pins, 1);` `set(pindirs, 1);` | `set` on the SET pin group |
| `x = osr;` `pins = y;` `pc = x;` | `mov` between registers (`pins` is the OUT group) |
| `x = !osr;` | `mov x, ~osr` |
| `x = reverse(osr);` | `mov x, ::osr` |
| `out(pins, 8);` | `out pins, 8` |
| `in_(pins, 1);` | `in pins, 1` |
| `pull();` `push();` | blocking `pull` and `push` |
| `pull().if_empty();` `push().if_full();` | only past the threshold |
| `pull().noblock();` `push().noblock();` | do not stall |
| `wait(pin(0) == 0);` | `wait 0 pin 0`; also `gpio(n)` and `irq(n)` |
| `wait(irq(1));` `wait(!pin(2));` | wait for 1, wait for 0 |
| `irq(4);` `irq_clear(4);` | set and clear an IRQ flag |
| `nop();` | `mov y, y` |

Side-set and delay follow the instruction: `out(pins, 1).side(0).delay(3);`.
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
| `dec(x)`, `dec(y)` | `x--`, `y--`: true when the register is not 0, and decrements it either way |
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
use ferisc::{fragment, program};

/// One clock pulse with a data bit; `hold` extra steps per phase.
#[fragment]
fn clock_bit(hold: u8) {
    out(pins, 1).side(0).delay(hold);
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
        irq(0).side(0);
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

Values are checked when the program is built: calling `uart_tx()` panics
with the offending statement if a delay does not fit, a `set` value exceeds
31, the program is longer than the 256 words of a state machine's
instruction memory, or a jump would leave its 32-word page (`jmp` encodes
the address within the page of the jump).
Mistakes in the shape of the program (an unknown register, a condition the
hardware does not have) are compile errors.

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
| `shift(..)` | `SHIFTCTRL` | `autopush`, `autopull`, `in_right`, `out_right`, `push_threshold = n`, `pull_threshold = n` |
| `coder(..)` | `CODECTRL` | the line coder: `tx`, `rx`, `nrzi`, `stuff_ones`, `resync`, `manchester`, `crc32`, `stuff_len = n`, `bit_steps = n`, `crc_poly = p` |

`shift(..)` and `coder(..)` start from the reset values (both directions
right, thresholds 32, coder off), and a bare name sets a flag;
`shift = value` and `coder = value` take a whole
[`Shift`](crate::config::Shift) or [`Coder`](crate::config::Coder) instead.
Values are build-time Rust, so they can use the function's parameters:

```rust
use ferisc::program;

/// Bit-stuffed frames: a zero after five ones, CRC-16 0x1021.
#[program(
    out_count = 1,
    set_count = 1,
    shift(autopull),
    coder(tx, stuff_ones, stuff_len = 5, bit_steps = steps, crc_poly = 0x1021),
)]
fn framer(steps: u8) {
    loop {
        out(pins, 1);
    }
}

assert_eq!(framer(4).config.coder.codectrl(), 0x1021_0359);
```

The host adds what depends on the board: the first GPIO of each pin group
and the `jmp pin` ([`Pins`](crate::config::Pins)), and the clock divider.
[`Program::registers`](crate::Program::registers) then gives the values of
`CLKDIV`, `EXECCTRL`, `SHIFTCTRL`, `PINCTRL` and `CODECTRL`:

```rust
use ferisc::config::Pins;

let program = ferisc::programs::uart::tx(8);
let registers = program.registers(5, Pins { out_base: 8, set_base: 8, ..Pins::default() });
assert_eq!(registers.pinctrl, 8 | 1 << 4 | 8 << 9 | 1 << 13);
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

[`Program::relocated`](crate::Program::relocated) moves a program to another
address so that several can share one instruction memory; it panics if a jump
would end up in another page than its target.

The macros expand to calls on [`Builder`](crate::Builder), which can be used
directly when a program is easier to generate than to write. The text
assembler is still there as `ferisc::asm::assemble`.
