# How AI was used

The competition allows AI tools if the write-up says how they were used.
This page is that account: what the AI did, what we did, how its work was
checked, and where it was wrong.

## At a glance

- **The AI wrote most of the code and text.** Claude (Anthropic, Claude
  Opus models, through Claude Code) wrote most of the RTL changes, the
  Rust frontend, the protocol programs, the tests, the proofs and the
  documentation, and it ran and read the layout runs.
- **We directed it.** We set the goal and the scope, made the decisions that
  shaped the chip, reviewed and merged the changes, ran the server and the
  CI, and handled the correspondence with the organizers.
- **The rule:** no result counts on the AI's say-so. Each claim in the
  documentation comes from a tool run, and the most important ones from
  tools the AI did not write: sigrok's decoders, the formal solvers, the
  signoff tools and the Tiny Tapeout precheck.
- **It was wrong several times.** The table
  [Where the AI was wrong](#where-the-ai-was-wrong-and-what-caught-it)
  lists cases and what caught them.

Commit messages carry no AI trailer, so the history does not record which
change came from where; this page is the record.

## How we worked

The project started from a Spade skeleton with its build, CI, LibreLane
flow and PYNQ-Z2 build (four units blinking LEDs from a fixed ROM, no
program loading). Everything that makes ferisc a protocol engine was built
from there with Claude, between 2 and 30 December 2026.

- **One task, one session.** We asked for work in plain language (often in
  French) in a project chat. A coordinating Claude session opened one
  session per task (a feature, a protocol batch, a timing fix, this
  write-up), each on its own branch. A session read the code, wrote the
  change, ran the tests and pushed the branch; we reviewed it and merged it.
- **Cloud for code, our server for layout.** Code sessions ran in a cloud
  sandbox (Verilator, SymbiYosys, sigrok). LibreLane cannot run there, so a
  separate Claude session on our own server ran the layout flows (about 130
  full runs, v4 to v131), static timing, Magic DRC, the precheck and the
  gate-level checks, and reported the numbers. That session made no
  commits; code changes always came from the cloud sessions.
- **Options, then our decision.** For each choice that changed the chip,
  Claude laid out the options with their measured cost and a
  recommendation; we chose. Within that direction Claude made the
  engineering choices (how to write a program, which flow setting to try
  first) and recorded the reasons in commit messages and
  [decisions.md](decisions.md).

## Who did what

| | Claude | Us |
| --- | --- | --- |
| Architecture | proposed and wrote the extensions: line coder, SCK-clocked host port, latch FIFOs with parity banks, FIFO link, fractional divider, wait timeout | chose them, and their order (FIFO link, then 8 words everywhere, then the faster host port) |
| Protocols | wrote the programs and their device models; wrote the held-out programs of both rounds after each draw | chose the protocol lists and asked for the held-out round |
| Verification | wrote the tests, the sigrok harness, the timing contracts, the 17 proofs and their reference models, the mutation script, the lockstep and equivalence flows | asked for each layer and for the independent judges |
| Layout | ran and analysed the flows, proposed every setting and SDC constraint, measured each before keeping it | ran the server and runners; decided when a candidate was final |
| Documentation | wrote `docs/`, the datasheet and this write-up | reviewed and edited them |

The decisions that changed the chip were ours. Examples:

- **60 MHz (3 December).** Claude's first study concluded the design should
  stay at 50 MHz. We asked again; a re-timing of a finished layout showed
  the failures came from wire estimates, not the architecture, and we moved
  to 60 MHz so that 10BASE-T fits ([D2](decisions.md#d2-60-mhz-system-clock)).
- **Stop at 8-word FIFOs (5 December)** rather than keep trying a 16-word
  join that kept failing hold.
- **The host port clocked by SCK (5 December)**, the option with an RTL
  change, over a clk/6 port that needed none
  ([D7](decisions.md#d7-the-spi-port-runs-on-the-hosts-clock)).
- **The SRAM IR-drop false short (5 to 12 December).** We kept the official
  power stripes, wrote to the organizers, and on their answer pinned
  LibreLane 3.1.0.dev4 with the IR-drop report on
  ([D14](decisions.md#d14-librelane-310dev4-with-the-ir-drop-report-on)).
- **Freeze the feature set (12 December)**: any-polynomial CRC and the
  fractional divider in, nothing removed, then make it route.

## What the AI did, and what checked it

| Claude does | Checked by | Result |
| --- | --- | --- |
| Writes 108 protocol programs | whole-chip tests through the pads; sigrok's decoders, which share no code with ferisc | 106 of 108 read or measured by an outside decoder (89 by sigrok, 17 by Wireshark or community sigrok decoders); the other 2 have no decoder and rest on our models |
| Writes programs for protocols nobody chose | held-out round: pool sealed by hash, seed from a later nixpkgs commit, sigrok judges | round 1: 8 of 8 read exactly, written in about 25 minutes for the frozen RTL; round 2: 8 of 8 read exactly |
| Writes the timing of each program | timing contracts on every path, for every parameter value; `timing.sby` | contracts caught a PJDL last bit of 12 steps and an AVR PDI clock 2 steps long between frames, both fixed before the results |
| Writes the RTL | 16 SymbiYosys proofs against reference models written from the documents | the proofs found places where the documents and the RTL disagreed (below) |
| Writes the tests | mutation testing, 148 mutants | first run killed 83 %; the survivors showed 4 real gaps; now 93 %, the 10 left proven equivalent |
| Changes flow settings and constraints | the full layout flow, STA at 3 corners, DRC, LVS, IR drop, precheck | about 130 runs; a setting stays only if its run signs off |
| Touches the netlist (clock gate guard) | formal key-point equivalence of the final netlist; gate-level lockstep | 6,738 of 6,738 points equivalent; 1,538,232 cycles, 0 mismatch |

## Where the AI was wrong, and what caught it

| What Claude said or did | What caught it | What changed |
| --- | --- | --- |
| Concluded 60 MHz was out of reach | our question; a re-timing of a finished layout | the chip runs at 60 MHz with +1.36 ns slack at the slow corner |
| Estimated a 4x4 FIFO crossbar at 250 to 350 cells | the layout run: +927 cells, global routing overflow 1,624 | replaced by a link on the host write bus |
| Added hold margin on the FIFO bank gates to fix 2 hold violations | the next run: 14 violations | reverted; the 16-word join was dropped |
| Called the SRAM short a tool artefact from reasoning alone | measurement: same layout, dev4 all connected, dev8 32 shorts; no Metal4 in the SRAM GDS there | claimed only after the measurement; confirmed by Tiny Tapeout |
| Blamed comment edits in the Spade sources for a changed netlist | rebuilding the same commit twice gave two netlists | the real cause (instance numbers that depend on thread order) is documented, the Spade compiler now runs on one thread, and the flow carries a guard for the effect |
| Its first clock gate guard misread the netlist after clock tree synthesis | replaying the failed CI state | guard fixed and validated on that state |
| Documented that `jmp x--` decrements a register of 0, that host writes land within 4 clocks, that `IMEM_PAGE[3]` is ignored | a whole-chip test and the proofs | documents fixed to match the RTL |
| Trusted tests after a failed Verilator build | the test framework had silently reused the previous build | build directory cleaned after every RTL change |
| Pushed a commit whose failing test a shell chain had hidden | the next test run | fixed in the following commit; test summaries are read before committing |

## What is not independent

The same model wrote the RTL, the programs, most device models and the
reference models of the proofs, so it could misread a specification the
same way twice. That is why the strongest claims rest on outside judges:
sigrok's decoders for the protocols, the held-out draw for the choice of
protocols, the signoff tools for the layout. Where only our own models
check a program (2 of 108), [programs.md](programs.md) says so. There is
no silicon and no recorded FPGA bench run yet.
