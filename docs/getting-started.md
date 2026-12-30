# Getting started

From a fresh clone to your own program running on the simulated chip, in
four steps. The simulation is the Spade RTL of the chip compiled by
Verilator, driven through the same pads and SPI port as the real chip, so
what works here is what to send to the silicon.

1. [Set up the tools](#1-set-up-the-tools)
2. [Run the tests](#2-run-the-tests)
3. [Write a program](#3-write-a-program)
4. [Run it on the chip](#4-run-it-on-the-chip)

Then: [on the real chip](#on-the-real-chip) and [where to go next](#where-to-go-next).

## 1. Set up the tools

The tools come from Nix ([install it](https://nixos.org/download/) with
flakes enabled). From the repository:

```sh
nix develop .#sim
```

This shell has the Spade compiler and its build tool `swim`, Verilator,
Icarus Verilog, cocotb, sigrok, SymbiYosys and Rust. CI uses the same shell. The
default shell, `nix develop`, adds LibreLane and the layout tools
([physical-design.md](physical-design.md#building-the-layout)); it is much
larger and only needed for the layout.

## 2. Run the tests

```sh
make test
```

`swim build` compiles the Spade sources into `build/spade.sv`, then
`cargo test --workspace` runs every Rust test: the frontend and the
assembler, then the whole-chip tests, which build a Verilator model of the
chip on first use (a minute or two). The test files:

| File | What it checks |
| --- | --- |
| `crates/ferisc-harness/tests/integration.rs` | Instructions, registers, FIFOs, IRQs, the SPI port at every SCK speed |
| `crates/ferisc-harness/tests/protocols/` | The protocol programs, one module per family of [programs.md](programs.md) |
| `crates/ferisc-harness/tests/ethernet.rs` | 10BASE-T against 802.3, with clock drift |
| `crates/ferisc-harness/tests/coder.rs` | The line coder against its reference model |
| `crates/ferisc-harness/tests/sigrok.rs` | Recorded pins read by sigrok's decoders (`sigrok-cli` comes with the shell) |
| `crates/ferisc-harness/tests/outside_judges.rs` | Recorded pins read by community sigrok decoders, fetched at pinned commits by `scripts/outside_decoders.sh` |
| `crates/ferisc-harness/tests/timing_contracts.rs` | The timing of every program, on every path |
| `crates/ferisc-harness/tests/getting_started.rs` | The example of this page |

To run part of them: `cargo test --test protocols serial::` (one family),
`cargo test --test protocols dmx512` (by name). Other checks are
`make formal` (proofs, about four minutes), `make tt-test` (cocotb on the Tiny Tapeout
top level) and `make tt-lockstep`; see [verification.md](verification.md).

## 3. Write a program

A program is a Rust function with `#[program]`. This one is an 8N1 UART
transmitter, eight steps per bit:

```rust
use ferisc::prelude::*;

/// 8N1 UART transmitter, 8 steps per bit.
#[program(out_count = 1, set_count = 1)]
fn uart_tx() {
    loop {
        pull(); // wait for a byte from the host
        set(pins, 0).delay(6); // start bit
        x = 7;
        for _ in 0..=x {
            shift_out(pins, 1).delay(6); // 8 data bits, least significant first
        }
        set(pins, 1).delay(6); // stop bit
    }
}
```

- `pull`, `set`, `shift_out` and the `x` register run on the chip, one
  instruction each; `.delay(6)` waits 6 more steps after one. Every
  instruction takes one step, so each bit lasts 1 + 6 + 1 = 8 steps: the
  `set` or `shift_out` with its delay, plus `set x` or the loop's jump.
- `out_count = 1, set_count = 1` say how many pins `shift_out` and `set`
  drive. Which pins is decided when the program is configured (step 4).
- The rest is ordinary Rust, evaluated when the function is called:
  `uart_tx()` returns the assembled program, and printing it gives the
  listing:

```text
.wrap_target
    pull
    set pins, 0 [6]
    set x, 7
    out pins, 1 [6]
    jmp x-- 3
    set pins, 1 [6]
.wrap
```

Six instruction words out of 256. [frontend.md](frontend.md) explains the
frontend in full (parameters, labels, side-set, the line coder), and
[isa.md](isa.md) what each instruction does.

## 4. Run it on the chip

`crates/ferisc-harness/tests/getting_started.rs` loads that program on the simulated chip and
checks what comes out of the pin. Its core is the host's side of the
conversation, written with the harness of `crates/ferisc-harness`:

```rust
h.load(&program);                                   // into program memory
let pins = Pins { out_base: 8, set_base: 8, ..Pins::default() };
h.configure_at(0, &program, programs::uart::step_hz(115_200, 8), pins);
h.exec(0, instr!(set(pins, 1)));                    // idle line high
h.write(Reg::txf(0), u32::from(b'h'));              // queue two bytes
h.write(Reg::txf(0), u32::from(b'i'));
h.enable(0b0001);                                   // start SM0
h.ticks(2 * 10 * 521 + 200);                        // two frames at 60 MHz
```

Each call is one or more SPI transactions, exactly as a microcontroller
would send them:

- `load` writes the instruction words into the state machine's memory;
- `configure_at` writes the clock divider (here `CLKDIV` 0x001B0040, a
  step every 65.105 clocks, 115,200 baud to 20 ppm), the pin mapping
  (TX on GPIO 8, which is `uo_out[0]`) and the rest of the program's
  setup;
- `exec` runs one instruction on a stopped state machine, `write` to
  `txf(0)` queues a word on its TX FIFO, `enable` starts it.

The test records `uo_out[0]` at every clock and decodes it the way a UART
receiver would: it finds "hi". Run it, with the listing:

```sh
cargo test --test getting_started -- --nocapture
```

Change the program or the bytes, and the test tells you what the line
did. To see the waves, `make waveform` opens in Surfer (from the default
shell, `nix develop`) the trace a test of `crates/ferisc-harness/tests/integration.rs` writes to
`build/ferisc.vcd`; any test can write one with `chip.open_trace`.

## On the real chip

On the Tiny Tapeout demo board the RP2350 is the host: it drives the SPI
pins (SCK `ui[0]`, CS `ui[1]`, MOSI `ui[2]`, MISO `uo[7]`) and sends the
same transactions. `host/` has a MicroPython driver for it and a first test,
[demo-board.md](demo-board.md) how to run them. [host-interface.md](host-interface.md#worked-example-a-115200-baud-uart)
lists the bytes for a UART like the one above, command by command, and
`test/test.py` is a small host in Python (cocotb) that loads a program and
runs an instruction through the pins alone; it also runs against the
gate-level netlist.

## Where to go next

| To... | Read |
| --- | --- |
| run it on the demo board | [demo-board.md](demo-board.md) |
| see what the chip is made of | [architecture.md](architecture.md) |
| write more complex programs | [frontend.md](frontend.md), [programs.md](programs.md#patterns) |
| look up an instruction or a register | [isa.md](isa.md), [host-interface.md](host-interface.md) |
| use CAN, USB or Ethernet framing | [line-coder.md](line-coder.md) |
| start from a working protocol | [programs.md](programs.md) |
| know how far the tests go | [verification.md](verification.md) |
| build the layout | [physical-design.md](physical-design.md) |
