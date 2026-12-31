# Verification

This page lists what is checked, how, and how far each check goes. The
short version:

| Claim | Evidence | Strength | Where |
| --- | --- | --- | --- |
| Each instruction, register and FIFO does what [isa.md](isa.md) and [host-interface.md](host-interface.md) say | 34 whole-chip tests through the pads and the SPI port | tested | `crates/ferisc-harness/tests/integration.rs` |
| The line coder follows its reference model | 11 tests against `crates/ferisc-harness/src/line/` (CAN, USB framing, both directions) | tested | `crates/ferisc-harness/tests/coder.rs` |
| The 108 protocol programs work | whole-chip tests against device and bus models | tested | `crates/ferisc-harness/tests/protocols/` (one module per family), `crates/ferisc-harness/tests/ethernet.rs`, `crates/ferisc-harness/tests/heldout.rs`, `crates/ferisc-harness/tests/heldout2.rs` |
| ...as an outside implementation reads them | sigrok's decoders on the recorded pads: 78 of the 108 programs, every one that sigrok has a working decoder for; 11 measuring or reading programs checked against sigrok's `timing`, `parallel`, `uart`, `spi` and `em4100`; 17 more read by Wireshark's `tshark` and community sigrok decoders at pinned commits: 106 of 108 | tested, independent | `crates/ferisc-harness/tests/sigrok.rs`, `crates/ferisc-harness/tests/protocols/`, `crates/ferisc-harness/tests/heldout.rs`, `crates/ferisc-harness/tests/heldout2.rs`, `crates/ferisc-harness/tests/outside_judges.rs`, `crates/ferisc-harness/tests/protocols/judged.rs`, `crates/ferisc-harness/tests/ethernet.rs` |
| Their timing is what the protocol needs, on every path | static timing contracts on all 108 programs, for every parameter value the programs accept | checked on all paths | `crates/ferisc-harness/tests/timing_contracts.rs` |
| A program that breaks its timing does not compile, and is never loaded | each program declares its contract in `#[program(timing(..))]`; the macro walks every path of the program for the parameter values it accepts and makes a late path a compile error at its statement (105 of the 108 programs checked while compiling, 16,277 parameter sets); every build checks the contract again, and the loader (`Contract::certify`, `Harness::load_certified`) refuses any interval a contract does not allow, saying which path | checked on all paths | `crates/ferisc-harness/tests/timing_contracts.rs`, `crates/ferisc/src/refusals.rs` |
| No edge of any program is late without the chip saying so | the step of every pin event is the sum of 1 + delay along the path (`timing.sby`, any program), steps come at floor(k * P) cycles (`clkdiv.sby`), and an instruction is held back only by a `wait`, the line coder's bit clock, or a FIFO, which raises the FDEBUG stall flag | proved | `formal/timing.sby` |
| Every instruction does what isa.md says from any state, the line coder sends and receives what line-coder.md says, the FIFOs never lose, duplicate or reorder a word (flop and latch versions), the CRC is the textbook CRC for every polynomial of 1 to 32 bits, the fractional clock divider never drifts, the bit helpers are exact; the core, the registers each state machine sees, the program memory path, the host port on each side of its clock crossing and across it, and the pins match the register map and pin tables | 16 of the 17 SymbiYosys proofs on the generated Verilog (15 unbounded, the clock crossing bounded) | proved | `formal/` |
| A program goes on when the state machine that runs it stops | with a [spare copy](spare-copy.md): main copy or spare stopped at every clock of a message (UART, CAN, SPI, I2C; every 13th clock for 10BASE-T), 9,684 stops, pads identical clock for clock and no received byte lost (another 600 stops) | tested | `crates/ferisc-harness/tests/spare.rs` |
| ...for any program | two state machines restarted together stay in the same state, and when one stops the pins, directions and IRQ flags do not change | proved | `formal/spare.sby` |
| ...on protocols nobody chose | two held-out rounds: each time 8 protocols drawn from a pool of 24 sealed by hash before a public seed existed, written after the RTL freeze with no RTL change; 8 of 8 read correctly by sigrok in each round | tested, held out | `heldout/`, `crates/ferisc-harness/tests/heldout.rs`, `crates/ferisc-harness/tests/heldout2.rs` |
| ...when someone else writes the programs | round 3: 18 drawn protocols written by six fresh AI agents from the documentation alone (no RTL, no simulator), judged by sigrok or device models sealed before they started: 13 of 18 on the first run, 14 of 18 once three judge errors were corrected, 18 of 18 after one correction each | tested, held out | `heldout/round3/`, `crates/ferisc-harness/tests/heldout3.rs` |
| ...on frames nobody chose | blind round: frames drawn at random from a seed given at run time (a public beacon for a held-out round), 12 protocols, decoded by sigrok | tested, blind | `crates/ferisc-harness/tests/sigrok.rs` (`blind_*`) |
| The tests would notice a bug | mutation testing on the final RTL: 147 of 149 mutants killed by the whole suite (134 by the script's own tests, 89.9 %), the 2 others equivalent | measured | `scripts/mutate.py`, [formal/README.md](../formal/README.md) |
| The latch memories of the chip behave like flop memories | random-traffic lockstep, every output every cycle | tested | `make tt-lockstep` |
| The routed netlist computes what the RTL does | formal equivalence by key points (every register, latch and SRAM pin, the clock tree included): 6,802 of 6,802 points on the netlist of the reference layout (each of the two layouts LibreLane 3.1.0.dev4 can give) ([physical-design.md](physical-design.md#at-a-glance)) | proved | `make gl-equiv` |
| ...and in simulation | gate-level lockstep on the reference layout: 8 seeds, 1,538,232 cycles, 0 mismatch; an earlier layout, before the shared clock: 16 seeds, 3,063,237 cycles, 0 mismatch, 0 X | tested | `make gl-lockstep` |
| ...with its real delays, at every corner | the reference layout's netlist with the SDF of the slow, typical and fast corners at 60 MHz: 0 mismatch; in detail, on the layout of 13 December (every cell and wire delay annotated): cocotb 2/2 and a transaction-level lockstep against the RTL (454 transactions, ~41k reply bits, every pad sequence) at each corner, 0 mismatch, 0 X; the slow corner at 100 MHz and one critical path at twice its delay both fail | tested | `make gl-sdf`, [test/sdf/results.md](../test/sdf/results.md) |
| The netlist answers on the Tiny Tapeout pins | cocotb on the RTL and on the gate-level netlist | tested | `test/test.py` |
| The host of the demo board drives the chip | the MicroPython files of `host/`, unchanged, on the RTL, through a model of the RP2350's PIO; not yet on a board | tested | `make host-test`, [demo-board.md](demo-board.md#how-it-is-tested) |
| The host identifies a bus it is told nothing about | `host/identify.py` on the RTL against 200 random buses of 8 protocols and 40 signals of other kinds, from a public seed later than the code: 199 identified with every pin, rate and byte right, 40 refused; not yet on a board | tested, sealed draw | `make identify-test`, [test/identify/](../test/identify/RESULTS.md) |
| The layout is manufacturable and meets timing | DRC, LVS, antenna, STA at 3 corners, IR drop, Tiny Tapeout precheck: all clean | signed off | [physical-design.md](physical-design.md) |
| It works on silicon | no chip yet | not done | |

"Tested" means checked on the cases the tests run; "proved" means for every
input sequence, within the stated assumptions.

## What the tests run on

The whole-chip tests (`make test`) simulate the Spade RTL with Verilator
through [Marlin](https://github.com/ethanuppal/marlin), driven from Rust.
They see only what the demo board's RP2350 sees: the pads and the SPI
protocol. `crates/ferisc-harness` is that host: it runs the SPI port at the speed
of the system clock (the hardest case), in single or quad lane, and offers
`load`, `configure`, `exec`, `write`, `read` and a per-cycle pin monitor.
There are 448 Rust tests in all: 314 in `crates/ferisc-harness/tests/` (nearly
all on the whole chip), 114 in the crates themselves and for the frontend, and
20 examples of the documentation.

## Protocol programs

Each program of [programs.md](programs.md) has a test that runs it on the
whole chip against a model of the other side:

- a **device model** that answers on the pins with the device's own timing:
  a DS18B20-like 1-Wire sensor, a JTAG TAP, an SWD debug port, an MDIO PHY,
  a DHT22, a PS/2 keyboard, a TV for HDMI CEC, a quad SPI flash, an HX711,
  a 93C46 EEPROM...;
- a **decoder** that reads the recorded line and checks bit times;
- **another program** on the same chip: the CAN transmitter and receiver
  on one bus, USB TX looped back to RX, a 2-port Ethernet bridge, the
  quadrature simulator feeding the quadrature counter.

Error cases are part of the tests: CAN frames with a corrupted bit, parity
errors, frames cut short, glitches, a receiver 1 % or 3 % slower than the
sender, an absent device.

### Independent decoders

The models above were written for ferisc. sigrok removes that bias: the
tests record the pads and hand them to [sigrok](https://sigrok.org/)'s
protocol decoders, which share no code or assumptions with ferisc, and
compare every annotation (bytes, fields, ACKs, CRC and parity verdicts,
warnings) with what was sent. The capture's sample rate is chosen so that
the test's step rate becomes the protocol's real rate, so the decoders check
the timing too. `crates/ferisc-harness/tests/sigrok.rs` holds 49 tests written for sigrok; 44
more tests in `crates/ferisc-harness/tests/protocols/` also hand their pins to it, receivers
included (sigrok then reads the line the receiver decoded). **78 of the 108
programs** are read by a sigrok decoder (the 6 of the first held-out round in
`crates/ferisc-harness/tests/heldout.rs`, the 2 new ones of the second in `crates/ferisc-harness/tests/heldout2.rs`); the other 30 have none that
sigrok ships, or none that reads them correctly. The list, program by
program, is in [programs.md](programs.md#independent-decoders). The
captures stay in `target/tmp/sigrok/` to open in PulseView.

For 13 of those 30 another outside judge exists. Wireshark's `tshark`
(in the sim shell) reads the 10BASE-T frames that `ethernet::tx` sends
and that `ethernet::rx` receives, as a pcap, and checks the Ethernet FCS
and the IPv4 and UDP checksums (`crates/ferisc-harness/tests/ethernet.rs`). Community sigrok
decoders read DShot, DCC, SENT, PPM, MIL-STD-1553, Joybus, HDLC, ISO 7816,
ARINC 429 and HX711, and SpaceWire, which runs on `parallel::out`
(`crates/ferisc-harness/tests/outside_judges.rs`). They are other people's
code: `scripts/outside_decoders.sh` fetches each at a pinned commit into
`target/outside-decoders` (the tests run it if that is missing); it only
renames each decoder's id to its directory and two annotation rows whose
ids clash, so that this libsigrokdecode loads them. Nothing of theirs is
copied into the repository. Where the host can make a bad
frame (a wrong CRC or parity bit), the test sends one and the judge must
see it as bad. Some judges show a field in their own way (the ARINC 429
one prints the data in wire order); the tests compare with that, and say
so. The programs that measure or read (pulse widths, densities, keys, a
logic analyser, an SSI encoder, a Manchester reader) are checked the other
way round: sigrok measures or decodes the same pins with `timing`,
`parallel`, `uart`, `spi` or `em4100`, and the program's numbers must agree
with sigrok's (`crates/ferisc-harness/tests/protocols/judged.rs`). **106 of the 108 programs**
are then read or measured by an outside implementation; 2 are not
(`quadrature::counter` and `biss::read`, with no decoder anywhere).

### Held-out round

Our protocols were chosen by us, so the catalog cannot show how the chip
does on protocols nobody picked. For the held-out round, a pool of 24
protocols that ferisc had no program for, each with a sigrok decoder, was
committed with its draw script and their hashes (`heldout/pool.txt`,
`heldout/draw.py`) before the seed existed: the first NixOS/nixpkgs
commit after 2026-12-13T16:15Z. Eight were drawn
([heldout/RESULTS.md](../heldout/RESULTS.md)): PJDL (PJON), AVR PDI, TI
SDQ, SDA 2506 EEPROM, EM4305 and T55x7 RFID writes, Gray-code encoders and
digital calipers. Each was then written for the frozen RTL and judged by
sigrok on the whole chip's pads (`crates/ferisc-harness/tests/heldout.rs`): **8 of 8 read
exactly**, and the new programs have timing contracts like the others.
The round found one limit, met in the programs and not the RTL: with a
side-set pin an instruction has at most 15 steps of delay, so the clocked
programs take phases of at most 16 steps (a slower clock comes from
`CLKDIV`).

A second round ran the same way on 2026-12-19 with a new pool of 24
([heldout/round2/](../heldout/round2/RESULTS.md)), seed: the first nixpkgs
commit after 21:45Z. Drawn: DS28EA00 1-Wire thermometer, AVR in-system
programming, 24xx I2C EEPROM, SIPI over LFAST, STM32 JTAG debug port,
X2444M NOVRAM, Z80 bus cycles, 93xx Microwire EEPROM. **8 of 8 read
exactly** (`crates/ferisc-harness/tests/heldout2.rs`), with two new programs (`z80::bus`,
`microwire::master`) and host helpers for the rest; no RTL change. The
results list the decoder limits the tests had to work around, and a slip
in the pool: four of its protocols ran on existing generic programs.

A third round ([heldout/round3/](../heldout/round3/RESULTS.md)) asked
whether someone else can program the chip from its documentation alone. 18
protocols were drawn from a sealed pool of 36 (seed: the first nixpkgs
commit after 2026-12-29T03:30Z); for each, a task sheet and a judge (sigrok
decoder or device model, each checked to accept a reference and refuse
broken copies) were committed before the authors started. The authors were
six fresh AI agents with the documentation and the frontend crates only:
no RTL, no simulator. **13 of 18 passed on the first run**; three judge
errors were then found and corrected in labelled commits (two of them had
failed a correct hand-in or correction), giving **14 of 18 right as handed
in**, and the other four passed after one correction each by their
authors with the judge's message in hand (`crates/ferisc-harness/tests/heldout3.rs`). The
authors' notes on what the documentation left out are published with the
results.

### Blind round

The frames of the tests above were chosen by whoever wrote them. The
`blind_*` tests of `crates/ferisc-harness/tests/sigrok.rs` draw them at random instead (lengths,
bytes, addresses, identifiers, SPI mode and word size, UART baud rate,
FlexRay sync and cycle fields, Modbus registers, ...), from a seed given
at run time, and check that sigrok reads back exactly what was drawn. 12
protocols: UART, SPI, I2C (writes, repeated start, reads), CAN, FlexRay,
Modbus RTU, I2S, WS2812, DMX512, Wiegand, NEC, SIRC and RC5 remotes, LIN.

    FERISC_BLIND_SEED=<any text> FERISC_BLIND_ROUNDS=200 cargo test --test sigrok blind

Without `FERISC_BLIND_SEED` the seed is the clock, so every run draws new
frames; a failure prints its seed and draw to replay it. For a held-out
round, take as seed a public random value published after the code is
frozen (a [drand](https://drand.love) round, for example): nobody could
have tuned the programs to it. 200 draws per protocol (2,400 frames, 1.5
minutes) pass.

### Timing contracts

`Timing::from_program` walks every path of a compiled program, without
running it, and returns the step counts between pin events.
`crates/ferisc-harness/tests/timing_contracts.rs` states, for every protocol program, the
intervals it must have (a formula of its parameters, checked at two
parameter sets, or the exact set). A branch one step longer than its twin or
a forgotten delay fails the test; the test shows this on two deliberately
broken programs. The contracts that follow from parameters are checked for
every value the programs accept (each single parameter from 0 to 255, pairs
to 63, triples to 31: 7,915 parameter sets in all), not at sample values.

The same contracts are written in the programs themselves, as
`#[program(timing(steps = [..], after_wait = [..]))]`, formulas of the
parameters. The macro builds each program while the crate compiles, for the
parameter values its `assert!`s accept (at most 1,024 sets a program), walks
it, and makes a path outside the contract a compile error that names the
parameter values and points at the statement where the late interval ends:
a late program does not compile. 105 of the 108 programs are checked this
way; the macro cannot build the other 3 on its own (`ethernet::tx` computes
a shift with `leading_zeros`, `parallel::capture` takes an `Option`,
`quadrature::counter` builds a jump table from a constant array). Every
build checks the contract again with the values given, so those 3, and
values the compile-time sweep skipped, are still checked before anything
runs. `contracts_are_checked_at_compile_time` asserts the per-program
counts.

The same walk is the loader's gate: `Contract::certify` (`ferisc::timing`)
refuses a program if any path gives an interval the contract does not
allow (late or early), a gap set by data where the protocol has none,
or a jump through `pc` without a waiver (the jump tables of `i2c::target`
and `quadrature::counter`), and lists each violation with its path through
the code. `Harness::load_certified` writes the program only when it is
accepted. Every catalog program passes with its contract;
`late_programs_are_refused` (`crates/ferisc/src/refusals.rs`) shows the refusals (a UART data bit one step
late, uneven branches, a counted busy wait).

The contracts count steps; `formal/timing.sby` proves that steps are what
the hardware does, for **every program**: with the instruction words free
at each fetch, any configuration (line coder on or off), any inputs, any
divider and host holds, pins and pin directions change only on the step an
instruction issues; after an instruction completes with delay d the next one
issues on exactly the (d + 1)-th step; and an instruction is held back only
by a `wait` whose condition is not met, by the line coder's bit clock, or by
a FIFO, which always raises the FDEBUG stall flag that the host can read.
With `clkdiv.sby` (step k at cycle floor(k * P)), the cycle of every pin
event is fixed by the path the program takes, which is what the contracts
add up: an edge cannot come late without the chip saying so. Together: a
program the loader accepts never moves a pin early or late while FDEBUG
shows no stall. Unlike the entries that check certificates in hardware, the
check runs on the host, before the program is written: the chip itself
does not refuse a program (the RTL is frozen). Details in
[programs.md](programs.md#timing-contracts).

## Formal proofs

`make formal` runs eighteen SymbiYosys proofs on the generated
`rtl/sv/ferisc.sv`, the same Verilog that is hardened, against reference models
written separately in `formal/` (about four minutes, with no warning left in
the logs). Together they cover every block of the chip, each against the
document that specifies it; a block that another proof covers is cut out
(its outputs left free), so each proof holds whatever the rest does.

| Proof | What it shows | Method |
| --- | --- | --- |
| `fifo.sby` | The FIFO never loses, duplicates or reorders a word; empty, full and head are always right | k-induction against a reference queue |
| `fifo_latch.sby` | The same with the chip's latch RAM and both clock phases, and the invariant that keeps the latches safe | k-induction, multiclock |
| `bits.sby` | Rotators, masks, bit reversals and capped adds equal their definitions | exhaustive (SMT) |
| `isa.sby` | Every instruction, from any state with any configuration and inputs, does what [isa.md](isa.md) says: stall or completion, next PC, X, Y, ISR, OSR, counts, delay, pins, side-set, FIFO push and pop, IRQ flags, `wait` timeout, restart | induction against a reference model of the ISA |
| `coder.sby` | The line coder's transmit side follows [line-coder.md](line-coder.md): bit period, stuff bits (both rules), NRZ, NRZI, Manchester, differential pair, CRC step per data bit, `set pins` | induction against the rules |
| `clkdiv.sby` | For every integer part and every fraction of CLKDIV, step k of a state machine comes at cycle floor(k * P), P = CLKDIV + 1 + FRAC / 256: no drift, ever | induction against an ideal time |
| `crc.sby` | For every polynomial of every width from 1 to 32 bits, one step of the hardware is one step of the textbook CRC, and the load mask is exact | exhaustive (SMT) |
| `coder_rx.sby` | The receive side of the line coder follows [line-coder.md](line-coder.md): bit period, stuff bits checked and dropped, Manchester halves and their errors, NRZ and NRZI decoding into ISR, CRC step, resync on edges | induction against the rules |
| `slot.sby` | Each state machine's configuration is its registers' bits as the tables of [host-interface.md](host-interface.md) give them, and its inputs are its own (enable, restart, program memory, hold, EXEC, FIFOs) or shared (pads, IRQ) | induction, state machines cut |
| `core.sby` | The core follows [host-interface.md](host-interface.md): every register reads back as the map says, IRQ flags, pad merge, CTRL, EXEC, TXF and RXF, the FIFO link, FDEBUG, program memory sharing | induction, state machines, FIFOs, host port and memories cut |
| `imem.sby` | What the host writes at `INSTR` is what the selected state machines fetch, and what the host reads back; a host access holds the state machine for a cycle | induction, one-word memory abstraction at any address |
| `spi_front.sby` | The SCK side of the host port follows the transaction format, single and quad lane: command, written words, read words bit by bit, MISO 0 while there is nothing to send, CS high starts over | induction on SCK |
| `host.sby` | The system clock side: one event per toggle, address increment (not at FIFOs), the read word prefetched one clock after it is asked for and 4 clocks after the SCK edge, a FIFO pops the word the host actually reads | induction, SCK side cut to its guarantees |
| `hostlink.sby` | Both sides together, across the clock crossing, SCK at the system clock rate with either phase: every written word arrives once, in order, at its address, within 4 system clocks (2 measured); every read word is the value of its address | bounded: 55 system clocks from reset, multiclock |
| `timing.sby` | For any program (instruction words free at each fetch), any configuration and inputs: pins change only when an instruction issues; the next issue comes exactly 1 + delay steps after a completion; a stall comes only from a `wait`, the line coder's bit clock, or a FIFO, and a FIFO stall always sets the FDEBUG flag | induction, no instruction model |
| `spare.sby` | A [spare copy](spare-copy.md): from any two states, one common restart puts two state machines in the same state; on the same inputs they stay there, for any program and configuration; when one stops, at any cycle, the pins, directions and IRQ flags get exactly what the other gives | induction, two state machines side by side |
| `top.sby` | The Tiny Tapeout wrapper follows the pin tables of [architecture.md](architecture.md#pins): host pins, quad lanes, GPIO inputs through two flops, outputs and directions, reset | induction, core cut |

Each proof has a cover task, so that its assumptions cannot hide the cases
that matter. Details and assumptions: [formal/README.md](../formal/README.md).

### The timing of each program, on the RTL

`timing.sby` proves the pacing for any program; a timing contract adds up
steps along the paths that `ferisc::timing` walks. `make formal-programs`
closes the gap for each of the 112 library programs (108 for protocols, 4
on the shared clock): one state machine of
the generated RTL runs the program, with its settings, everything else
free, and the proof shows that it only runs the program's words, takes
only the paths the walk follows (a jump through `pc` included), keeps the
exact pacing, and changes pins only at the instructions the walk counts.
So each contract holds on the chip, not only in the model. **112 of 112
prove** (about 11 minutes on 4 cores, in parallel), and 5 of 5 wrong walks
are rejected. Details: [formal/README.md](../formal/README.md#the-timing-of-each-program-on-the-rtl-make-formal-programs).

## Mutation testing

`scripts/mutate.py` makes copies of the Spade source with one small bug each
and runs the chip tests on them. Of 148 mutants that compile, the tests
alone killed 123 (83 %). The survivors pointed at four real gaps, which new
tests and `bits.sby` now cover: **138 of 148 are killed (93 %)**, and each
of the 10 left is shown to change nothing observable. The table is in
[formal/README.md](../formal/README.md#result-december-2026-150-mutants-seed-1).

Run again on the RTL with the shared clock (a new draw of 150): 134 of 149
killed by the script's tests and proofs (89.9 %), and 147 of 149 once the
15 survivors go through the rest of the suite; the 2 left change nothing
observable ([formal/README.md](../formal/README.md#result-with-the-shared-clock-30-december-2026-150-mutants-seed-1)).

## Lockstep comparisons

`test/lockstep/tb.sv` runs two builds of the chip side by side under the
same random host traffic (SPI transactions at random SCK speeds, random
programs and configuration, random input pins) and compares every output on
every cycle.

| Target | Compares | Typical run |
| --- | --- | --- |
| `make tt-lockstep` | the latch memories of the chip against flop memories (the FPGA build) | CI, every push |
| `make -C test/lockstep REF=old/ferisc.sv` | the current RTL against another generated `ferisc.sv` | before an RTL refactor |
| `make gl-lockstep NETLIST=...` | the routed netlist of a hardening run, in zero delay, against the RTL | 8 seeds, about 1.5 M cycles (CI, and the reference layout: 1,538,232 cycles, 0 mismatch); an earlier layout: 16 seeds, 3,063,237 cycles, 0 mismatch |

The gate-level comparison checks that synthesis, resizing, hold buffers and
the clock tree kept the function. It does not check timing: that is static
timing analysis ([physical-design.md](physical-design.md#timing)).

## Netlist equivalence

`make gl-equiv NETLIST=... LIBERTY=... RTL_DIR=...` proves, with Yosys
only, that the routed netlist of a hardening run computes the same next
state and the same outputs as the `ferisc.sv` it was built from, for every
state and every input. The netlist's cells are replaced by their liberty
functions (hold buffers, clock buffers and delay cells become wires), every
register and latch of the RTL is paired with its netlist counterpart and
cut, the four SRAM macros are cut by pin, and SAT proves every compared
input (data, clock, enable, reset, SRAM pins) equal on both sides; the
clock pins being compared, the clock tree and the FIFO clock gates are
checked too. The two small state machines that synthesis re-encodes
one-hot go through the same Yosys pass in the RTL first. Method and limits:
[scripts/gl_equiv/README.md](../scripts/gl_equiv/README.md).

| Netlist | Registers paired | Compare points | Result |
| --- | --- | --- | --- |
| **Reference layout** (v135, 30 December 2026, with the shared clock, `ferisc.sv` md5 `1c5b12da…`), and the second layout LibreLane 3.1.0.dev4 can give (v142) | all | 6,802 | **6,802 proven: equivalent**, for each of the two |
| The same RTL laid out by LibreLane 3.1.0 (v139; the FDEBUG bits that are always 0, which 3.1.0's Yosys removes, masked) | all | 6,778 | **6,778 proven: equivalent** |
| Earlier layout of 29 December 2026 (v131, before the shared clock, `ferisc.sv` md5 `7a6281a7…`) | all | 6,738 | **6,738 proven: equivalent** |
| Earlier layout: master CI of 13 December 2026 (3f05747, run 49060262964, netlist md5 `73c0f013…`), against its own `ferisc.sv` (md5 `2cf0d3fa…`) | 4,447 of 4,447 (1 stored inverted) | 6,738 | **6,738 proven: equivalent** (9 min 40 s) |
| Earlier layout of 22 December 2026 (v125, same `ferisc.sv` as v131) | all | 6,738 | **6,738 proven: equivalent** |
| Earlier layout, on the build machine (v123, its own `ferisc.sv`) | 4,447 of 4,447 | 6,738 | **6,738 proven: equivalent** |
| The netlist of 13 December with one AND cell of the core changed into an OR (counter-test) | 4,447 | 6,738 | 6,734 proven; the 4 fed by that cell (`A_DIN[6]` of the four program SRAMs) not: fails, as it must |
| CI run of 6 December 2026 (v88 design) | 4,319 of 4,319 | 6,482 | 6,482 proven: equivalent (7 min 30 s, 6 GB) |

A wrong pairing can only make the proof fail. What it trusts: the liberty
functions of the cells, Yosys's FSM re-encoding of those two state
machines (7 bits), and the SRAM macro (a black box on both sides). Timing
is static timing analysis's job.

## Gate-level smoke test

`test/test.py` (cocotb, Icarus) resets the chip, reads `ID` at several SCK
speeds, loads a program, reads it back and runs an instruction through
`EXEC`. CI runs it on the RTL and on the hardened netlist (`gl_test` job).

## Continuous integration

| Job | Runs |
| --- | --- |
| `test` | `make test`, `make tt-test`, `make host-test`, `make identify-test`, `make tt-lockstep`, `make formal` |
| `gds` | the Tiny Tapeout action with LibreLane 3.1.0.dev4 ([physical-design.md](physical-design.md)) |
| `gl_test` | cocotb on the netlist, then the gate-level lockstep (8 seeds) |
| `precheck` | Tiny Tapeout precheck (IHP DRC in deep mode) |
| `docs` | the datasheet PDF from `docs/info.md` |

Every job runs on a pushed tag or a manual run, not on branches or pull
requests: the RTL is frozen. Jobs run on the project's own runners; the
repository variable `FERISC_RUNNERS=hosted` (or the manual run's `hosted`
box) sends them to GitHub-hosted runners instead (see the comment at the top
of `.github/workflows/ci.yaml`).

## What is not verified

- **Silicon.** There is no chip yet; everything here is simulation, proof or
  signoff.
- **Setup and hold in simulation.** The SDF simulation (`make gl-sdf`)
  annotates every cell and wire delay at three corners, but Icarus ignores
  the timing checks of the cell models, so a violated setup or hold shows
  only as a wrong value or an X, not as a flagged violation. Setup and hold
  are covered by static timing analysis at the signoff corners.
- **Refusal on chip.** The checks that refuse a program outside its timing
  contract run in the compiler and the host's loader; the chip runs
  whatever it is given.
- **The whole chip in one proof.** Each block is proved against its
  document with the blocks around it cut out, and the proofs meet at the
  same interfaces; the chip as one piece rests on the whole-chip tests.
  The clock crossing of the host port is proved bounded (55 system clocks
  from reset, SCK at full rate); slower SCK, which only leaves more time,
  is covered by `spi_front.sby` and `host.sby` and by the tests.
- **Device models.** Except for the sigrok decoders, the models of the other
  side were written for this project and can share a misreading of a
  specification with the program.
- **The pads.** The port is verified with SCK up to the system clock in RTL
  and in STA to the pins. The real limit at high SCK is the pad and board
  delay, which a host should calibrate (see
  [host-interface.md](host-interface.md#timing-of-the-port)).
