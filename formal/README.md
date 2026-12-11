# Formal proofs and mutation testing

The simulation tests (`make test`, `make tt-test`, `make tt-lockstep`) show
that the chip does what the tests ask. The proofs here show that some parts
are right for **every** input sequence, and the mutation testing measures
how many small bugs the simulation tests would catch.

## Proofs (`make formal`)

They run with SymbiYosys on the generated `src/ferisc.sv`, the same Verilog
that goes into the chip, against reference models written independently in
`formal/`. `make formal` regenerates the Verilog and runs all of them (about
a minute). Each proof has a cover task that shows its assumptions do not rule
out the interesting cases (a full FIFO, a push and a pop together, a flush,
a 17-bit CRC, ...).

| Proof | What it shows | How |
|---|---|---|
| `fifo.sby` | The FIFO (8 words, any depth 1 to 8) never loses, duplicates or reorders a word; empty, full and head are always right, through any mix of pushes, pops and flushes. | k-induction against a reference queue, simulation RAM model (flops). |
| `fifo_latch.sby` | The same with the real latch RAM of the chip (two master latch banks, word latches), with both clock phases. Also proves the invariant that makes the latches safe: a write always goes to the open bank, and the next write goes to the other one. | k-induction, `multiclock on`, the assertions in `src/ferisc_ram.sv` (`ifdef FORMAL`). |
| `crc.sby` | For every polynomial of every width from 1 to 32 bits, every state and every input bit: one step of the register is one step of the textbook w-bit CRC (so after any message the top w bits are its CRC), the load mask keeps exactly the CRC bits, and bits below the CRC stay 0. | Exhaustive (SMT) on `crc_step` and `crc_mask`. |

The proofs assume a reset of at least two cycles with nothing pushed during
it: the write bank register of the latch RAM has no reset of its own and
takes the parity of the write pointer at the first edge.

## Mutation testing (`scripts/mutate.py`)

The script makes many copies of the Spade source with one small bug each (a
comparison turned around, `&&` for `||`, a constant off by one, a negation
dropped, ...), and runs the Rust/Marlin chip tests on each. A mutant the
tests reject is killed. A survivor is a change no test notices: either the
behaviour is not tested, or the change does not change the behaviour (for
example a bit that no output depends on). It runs in a copy of the
repository, since it edits the sources:

    cp -a . /tmp/ferisc-mut && cd /tmp/ferisc-mut
    nix develop .#sim -c python3 scripts/mutate.py --count 150 --seed 1

The report goes to `mutation/report.md`, with the list of survivors.
