# Formal proofs and mutation testing

The simulation tests (`make test`, `make tt-test`, `make tt-lockstep`) show
that the chip does what the tests ask. The proofs here show that some parts
are right for **every** input sequence, and the mutation testing measures
how many small bugs the simulation tests would catch.

## Proofs (`make formal`)

They run with SymbiYosys on the generated `chip/sv/ferisc.sv`, the same Verilog
that goes into the chip, against reference models written independently in
`chip/formal/`. `make formal` regenerates the Verilog and runs all eighteen (about
four minutes, no warning in the logs). Each proof has a cover task that shows its assumptions do not rule
out the interesting cases (a full FIFO, a push and a pop together, a flush,
a 17-bit CRC, ...).

| Proof | What it shows | How |
|---|---|---|
| `fifo.sby` | The FIFO (8 words, any depth 1 to 8) never loses, duplicates or reorders a word; empty, full and head are always right, through any mix of pushes, pops and flushes. | k-induction against a reference queue, simulation RAM model (flops). |
| `fifo_latch.sby` | The same with the real latch RAM of the chip (two master latch banks, word latches), with both clock phases. Also proves the invariant that makes the latches safe: a write always goes to the open bank, and the next write goes to the other one. | k-induction, `multiclock on`, the assertions in `chip/sv/ferisc_ram.sv` (`ifdef FORMAL`). |
| `bits.sby` | The rotators, masks, bit reversals and the capped counter add of `chip/src/bits.spade` (shifts, pin groups, shift counters) equal their plain definition for every input. | Exhaustive (SMT). |
| `clkdiv.sby` | The clock divider of a state machine, for every integer part (0 to 65535) and every fraction (0 to 255/256): step k comes at cycle floor(k * P), P = CLKDIV + 1 + FRAC / 256, however long it runs. The steps never drift and are never a whole cycle late. | Induction on an invariant against an ideal time kept by the proof (no multiplication), on the state machine as generated. |
| `host.sby` | The system clock side of the host port (`host_spi` in `chip/src/host.spade`), with the SCK side replaced by free toggles under its guarantees, for transactions of any length: each toggle gives exactly one event 2 clocks after it is first seen; `addr` is the command's address, then increments after each written or taken word, except at FIFO addresses; `write` carries the address and the word, once per word; `read_req` names one clock ahead the address `load` takes; the word held for the SCK side is the `rd_data` of that cycle and changes only then (4 clocks after the toggle); `read_done` names the address of the word being sent, so a FIFO pops the word the host reads. Holds with events only 2 clocks apart (the SCK side gives 5 or more). Changing any of 4 rules of the model makes it fail. | Induction, depth 3 (about 1 s). |
| `imem.sby` | The program memories as the host and the state machines use them, against [docs/host-interface.md](../../docs/host-interface.md): each memory is replaced by a sound one-word abstraction at a free address, the state machines, FIFOs and host port are cut (the host keeps its proven contract). A host write to `INSTR + a` reaches memory k at `page * 32 + a` exactly when `IMEM_PAGE[4 + k]` is set; a fetch the host does not disturb returns the last word written there, without hold; a host access holds the state machine for the next cycle; a host read returns the word of the lowest selected memory (memory 0 if none). Changing any of 5 rules of the model makes it fail. | Induction, for every address. |
| `isa.sby` | **The whole instruction set.** One state machine of the chip against a reference model of the eight instructions written from [docs/isa.md](../../docs/isa.md), for every instruction word, register value, configuration and input, with any clock divider and host holds: when an instruction stalls or completes, the next PC (wrap, jumps, `out pc`, `mov pc`, forced instructions), X, Y, ISR, OSR and their counts (shifts both ways, autopush, autopull, thresholds), the delay, `mov crc`, the pins and pin directions written (OUT and SET groups, side-set over them), the FIFO push and pop (blocking or not), the IRQ flags set and cleared (`irq`, `wait 1 irq`, `jmp pin` with `jmp_irq`), the `wait` timeout, restart, and the FDEBUG stall flags. The line coder may be on: its line operations (`out pins`, `in pins`, `set pins`) are `coder.sby`'s and `coder_rx.sby`'s, every other instruction is checked here. Changing any of 4 rules of the model makes it fail. | Induction: from any state, one step of the design equals one step of the model (about 5 s). |
| `coder.sby` | The transmit side of the line coder against the rules of [docs/line-coder.md](../../docs/line-coder.md), for every coder configuration and state: a line operation waits for the bit period, sends a stuff bit first when one is due (a run of equal levels takes the opposite one; a run of ones takes a zero, NRZI coded) or the pending second half of a Manchester bit, without completing; otherwise it sends the bit NRZ, NRZI or Manchester coded on the first OUT pin and its complement on the second, steps the CRC with the data bit, and completes; `set pins` sends a raw level and starts a new run. Changing any of 5 rules of the model makes it fail. | Induction, one step per cycle, no side-set, receive side off (it is tested against `chip/harness/src/line/`). |
| `coder_rx.sby` | The receive side of the line coder against [docs/line-coder.md](../../docs/line-coder.md), for every coder configuration and state: a receiving line operation waits for the bit period; a due stuff bit takes a period of its own, is checked (stuff error flag on a wrong level) and dropped without completing; in Manchester mode the first half takes a period of its own and a bit without its mid-bit transition is flagged; otherwise the bit is decoded (NRZ, NRZI), shifted into ISR (autopush included) and steps the CRC; `set pins` sets the level and starts a new run; with `resync` an edge reloads the bit timer to just under half a period (one step more when the edge comes on a sample). Changing any of 4 rules of the model makes it fail. Found: a Manchester `in` that waits on a full RX FIFO flags its bit on each waiting step (the bit is lost then anyway). | Induction, one step per cycle, transmit side off. |
| `core.sby` | The core around the state machines against [docs/host-interface.md](../../docs/host-interface.md), with the state machines, FIFOs, host port and program memories cut out (their outputs free): every register reads back as the map says (reset values, unlisted bits 0 and ignored); IRQ flags (host clear, IRQ_FORCE, `irq`, coder errors; sets win); pads (a pin keeps its level unless written, the highest-numbered state machine wins); CTRL enable and one-cycle restart; EXEC pending until done or restart; TXF pushes and RXF pops (link, empty reads); the FIFO link (turns, no move during a host write, every fed TX FIFO at once when all have room); FDEBUG (sticky, write 1 to clear, events win); program memory port sharing. Changing any of 6 rules of the model makes it fail. Found: `IMEM_PAGE[3]` is stored and read back (the map now says so). | Induction, `cutpoint` on the cut parts. |
| `slot.sby` | What each of the four state machines sees, against the register tables of [docs/host-interface.md](../../docs/host-interface.md), with the state machines, FIFOs, host port and program memories cut out: every configuration field is the bits the tables give (CLKDIV, EXECCTRL, SHIFTCTRL, PINCTRL, CODECTRL, CRCPOLY; thresholds of 0 mean 32; the CRC register spans from the lowest set bit of CRCPOLY up), and its inputs are its own enable, restart, program memory, hold, pending EXEC and FIFOs, the synchronised pads and the IRQ flags. Changing any of 5 rules of the model makes it fail. | Induction, cut at the state machine outputs after flattening. |
| `spi_front.sby` | The SCK side of the host port (`chip/sv/ferisc_spi.sv`) against the transaction format of [docs/host-interface.md](../../docs/host-interface.md), single and quad lane, for transactions of any length: at the last command edge `cmd` is the byte sent and `cmd_t` toggles; at the last edge of each written word `wr_data` is the word and `wr_t` toggles; MISO is 0 during the command and dummy edges, then sends each read word MSB first (the `rd_data` of the edge that ends the previous word or the dummy cycles); `take_t` toggles when the host samples the first bit of a read word; CS high starts over. Changing any of 4 rules of the model makes it fail. | Induction on SCK, CS as asynchronous reset. |
| `hostlink.sby` | **The whole host port across its two clocks**: the SCK side and the system clock side together, SCK at the system clock rate (the worst case for the crossing) with either phase, against the transaction format and timing of [docs/host-interface.md](../../docs/host-interface.md): each written word gives one write, in order, with its data and address (+1 a word, not for FIFOs), within 4 system clocks of its last SCK edge; each read word is the value of its address, every bit as the host samples it; MISO is 0 during the command and dummy cycles. Changing any of 4 rules of the model makes it fail (one of them: writes within 1.5 clocks, the real bound being 2). | Bounded: 55 system clocks from reset (6 quad words), `multiclock on`, ABC `bmc3`, write and read tasks (about 2 minutes). |
| `timing.sby` | **The timing of every program.** One state machine with the instruction words free at each fetch (so any program, any EXEC), any configuration (line coder on or off), any inputs, any divider and host holds: a step comes only on a divider tick of a running machine (`clkdiv.sby` proves when); pins and pin directions (instruction, side-set, line coder) change only on the step an instruction issues; after an instruction completes with delay d, the next issues on exactly the (d + 1)-th step, after a stall on the next step; an issue stalls only on a `wait` whose condition is not met, on the line coder's bit clock, or on a FIFO, and a FIFO stall always raises the FDEBUG stall flag. So the cycle of every pin event is the sum of 1 + delay along the program's path (what `Timing::from_program` adds up), and no edge is late without the chip saying so. Changing any of 3 rules of the model makes it fail (bounded check, depth 12). | Induction, no instruction model (about 3 s). |
| `spare.sby` | A spare copy of a program ([docs/spare-copy.md](../../docs/spare-copy.md)). Two state machines with the same configuration, for every program, configuration and input: from any two states, one restart of both in the same cycle puts them in the same state; on the same inputs they stay there and give the same outputs, FIFO pushes and pops included; once the main one stops, at any cycle, what the pads and the IRQ flags get is exactly what the spare gives, whichever of the two has priority on the pins. Two rules of the design are taken as given, proven elsewhere: the pin merge (`core.sby`) and a FIFO link that feeds both in the same cycle (`core.sby`). Changing any of 3 rules of the model (no common restart, a stopped copy that still runs, FIFO flags that differ) makes it fail. | Induction, depth 2 (about 10 s). |
| `deadline.sby` | The deadline of `wait 1 time` on the shared clock, for any program, divider and host activity: a wait that completes on its condition is never early, and less than one step after the deadline (in the very cycle with `CLKDIV` 0) or the late flag is raised; undisturbed at one step per clock, a wait that began in time completes at the deadline without the flag. | Induction (under 15 s). |
| `top.sby` | The Tiny Tapeout wrapper (`chip/src/main.spade`) against the pin tables of [docs/architecture.md](../../docs/architecture.md#pins), with the core cut out: host SCK, CS, MOSI and quad lanes on `ui`, MISO on `uo[7]` and quad lanes on `uo[6:4]` instead of GPIO 12 to 14; GPIO inputs 0 to 15 (`uio_in`, `ui[7:3]`, then 0) through two flops; GPIO outputs and directions on `uio_out`, `uio_oe` and `uo[6:0]`; the reset registered once and set from power-up. Changing any of 5 rules of the model makes it fail. | Induction (under 1 s). |
| `crc.sby` | For every polynomial of every width from 1 to 32 bits, every state and every input bit: one step of the register is one step of the textbook w-bit CRC (so after any message the top w bits are its CRC), the load mask keeps exactly the CRC bits, and bits below the CRC stay 0. | Exhaustive (SMT) on `crc_step` and `crc_mask`. |

The proofs assume a reset of at least two cycles with nothing pushed during
it: the write bank register of the latch RAM has no reset of its own and
takes the parity of the write pointer at the first edge.

## The timing of each program, on the RTL (`make formal-programs`)

`timing.sby` proves the pacing rules for any program; the timing contracts
(`#[program(timing(..))]`, checked by the compiler and the loader) add up
step counts along the paths `ferisc::timing` walks. What links the two is
the walk itself: that the chip runs the paths the walk follows, and
changes its pins only where the walk counts a pin event. `chip/formal/program.sv`
proves this for each library program, on the generated `chip/sv/ferisc.sv`:

- `software/ferisc/examples/formal_programs.rs` writes, for each of the 112
  programs (108 for protocols, 4 on the shared clock) at the parameters its tests use, a header with its words, its
  wrap, side-set, shift and line coder settings, and the control flow of the
  walk (`Program::control_flow`): the successors of each instruction, which
  instructions are pin events, which can be reached from address 0.
- `program.sv` puts one state machine of the chip on a program memory that
  holds that program, with those settings, and leaves everything else free:
  pins, FIFOs, IRQ flags, divider, host holds, enable and restarts (no EXEC,
  no host write to the program while it runs). From any state it shows that
  the state machine only runs words of the program, reachable ones, at
  their own address; that after each completed instruction the next one is
  a successor the walk lists (a jump through `pc` included: the walk says
  "anywhere in the program", the proof shows it stays there); that the
  next issue comes exactly 1 + delay steps later and a stall has one of the
  causes of `timing.sby`; and that pins and pin directions change only when
  an instruction the walk counts as a pin event issues.

So every interval a contract bounds is an interval of the chip. All 112
prove; the cover task shows that two instructions complete in a row.

Speed: the proofs are independent, so `chip/formal/prove_programs.sh` runs them
in parallel (`JOBS`, default all cores; about 11 minutes on 4 cores; each
proof takes at most about 20 s, and most of the time goes to the cover of
`can::tx`, whose first two instructions complete only after 34 steps). Each runs two engines at once and takes the first
answer: k-induction (bitwuzla, depth 2) proves most programs in seconds,
and ABC's PDR finds the invariant that `quadrature::counter`'s jump table
needs (the index it computes is always 32 to 47), which induction alone
does not. The program's tables are kept as logic (`proc -norom`): a ROM
memory would be free in an induction step and the proof would fail.

`chip/formal/mutate_programs.sh` checks that the proofs can fail: five headers
with one fact of the walk made wrong (a successor dropped, a pin event
dropped, a branch target moved, the jump table one entry short, another
word than the walk at an address) are all rejected.

## Mutation testing (`chip/formal/mutate.py`)

The script makes many copies of the Spade source with one small bug each (a
comparison turned around, `&&` for `||`, a constant off by one, a negation
dropped, ...), and runs the Rust/Marlin chip tests on each. A mutant the
tests reject is killed. A survivor is a change no test notices: either the
behaviour is not tested, or the change does not change the behaviour (for
example a bit that no output depends on). It runs in a copy of the
repository, since it edits the sources:

    cp -a . /tmp/ferisc-mut && cd /tmp/ferisc-mut
    nix develop .#sim -c python3 chip/formal/mutate.py --count 150 --seed 1
    nix develop .#sim -c python3 chip/formal/mutate.py --count 150 --seed 1 --formal --recheck

The second run puts the survivors through the formal proofs too. The
report goes to `mutation/report.md`, with the list of survivors. A run
stops cleanly between mutants with `--max-seconds` and resumes where it was.

### Result with the shared clock (30 December 2026, 150 mutants, seed 1)

On the RTL with the shared clock (commit `aca5684`), so a new draw of
sites. 149 mutants compiled. With the tests and proofs the script ran then
(the four chip test sets, `bits`, `crc`, `fifo`, `fifo_latch`), **134 of 149
are killed (89.9 %)**, 3 of them by a proof only; 11 of the kills are
timeouts, each confirmed by at least 4 tests that fail when run alone. The
15 survivors were then put through the rest of the suite
(`chip/harness/tests/shared_clock.rs` and the proofs `deadline`, `isa`, `core`, `host`,
`coder`, `coder_rx`, ...), which kills 13 of them: **147 of 149 with the
whole suite**. The script now runs those too. Every mutant that changes the
deadline or the late flag directly is killed by `chip/harness/tests/shared_clock.rs` and
by a proof. The 2 left change nothing that can be observed:

| Mutant | Why nothing changes |
|---|---|
| `is_op` shift 13 -> 12 (`sm.spade`) | Function no longer used. |
| Host write data when nothing is written, 0 -> 1 (`core.spade`) | Every use is gated by a write. |

### Result (December 2026, 150 mutants, seed 1)

148 mutants compiled. The chip tests alone killed 123 (83 %). The survivors
showed four real gaps, now covered: the bit helpers (now proven by
`bits.sby`, 9 mutants), `push iffull` exactly at the threshold, the
per-state-machine FSTAT and FDEBUG bits, the IRQ flag cleared by a taken
`jmp pin` with `jmp_irq` (the test's `mov isr` cleared it by accident in the
mutant), and X, Y and the CRC cleared by a restart. With them, **138 of 148
are killed (93 %)**. The 10 left change nothing that can be observed:

| Mutant | Why nothing changes |
|---|---|
| `is_op` shift 13 -> 12 (`sm.spade`) | Function no longer used. |
| `push_need` with `>` instead of `>=` | At equality both give 0. |
| `low_mask32` with `n >= 33` | `n` is at most 32, and n = 32 gives all ones either way. |
| `sat_add32` with `sum > 32` | At 32 both give 32. |
| FIFO write data `unwrap_or(1)` | Only used when nothing is written. |
| `rst` register initial value (`main.spade`) | Simulation start value; the reset pin sets it. |
| `pull noblock` on an empty FIFO also pops | A pop of an empty FIFO does nothing (proven by `fifo.sby`). |
| `side_count` 6 or 7 clamped to 4 | Out of range (0 to 5), never generated. |
| `wait` on reserved source 3 | Reserved encoding, never generated (this run predates the shared clock, which now uses source 3). |
| Resync half period with `bit_steps = 0` | One step per bit: resync has nothing to centre. |
