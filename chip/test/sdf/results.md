# Results, 2026-12-14

Inputs: the layout of 13 December, from the master CI run 49060262964 (commit 3f05747,
LibreLane 3.1.0.dev4, IHP PDK 89d42ee; the same netlist as the formal
gl-equiv of `docs/verification.md`). `src/` is unchanged from 3f05747 to
this branch, so the RTL reference is the current `src/ferisc.sv`.

| File | md5 |
| --- | --- |
| `final/nl/tt_um_marcantoinem_ferisc.nl.v` | `73c0f0133023eda7b6274a36d66179a6` |
| `final/sdf/nom_slow_1p08V_125C/...sdf` | `8199ce6f87e400dc3365614128103820` |
| `final/sdf/nom_typ_1p20V_25C/...sdf` | `f6666586e4049bd4446f30ae029ccb25` |
| `final/sdf/nom_fast_1p32V_m40C/...sdf` | `7063dbf7040c2d147190276987e3adc2` |

Tools: Icarus Verilog 13.0, cocotb 2.0.1 (`nix develop .#sim`). Clock
60 MHz (16.667 ns) at every corner; STA of that run: setup met at slow
(SRAM to FIFO latch paths at 0 slack with time borrowing, the rest
positive), hold worst +0.197 ns at fast.

## Annotation (`sdf_prep.py`, `build/<corner>/prep.txt`)

| | slow | typ | fast |
| --- | --- | --- | --- |
| delay pick | max | max | min |
| SDF cells annotated | 41,959 | 41,959 | 41,959 |
| model arcs without delay | 0 | 0 | 0 |
| SDF entries without instance or arc | 0 | 0 | 0 |
| INTERCONNECT in SDF | 88,622 | 88,622 | 88,622 |
| of which non-zero, kept as delay cells | 61,050 | 61,816 | 60,012 |
| of which exactly 0 at that pick | 27,572 | 26,806 | 28,610 |
| SRAM per-bit delay cells | 60 | 59 | 59 |
| pin pairs folded from COND | 23,449 | 23,449 | 23,449 |
| timing checks dropped | 30,758 | 30,759 | 30,759 |
| `SDF ERROR` / `SDF WARNING` from vvp | 0 | 0 | 0 |

Not annotated, by design: tie cells (no arcs in the model); fill, decap and
antenna cells (removed); the SRAM `A_BIST_CLK -> A_DOUT` arc (BIST port tied
off, not in the SDF).

## cocotb (`chip/test/test.py`)

| Corner | reset_and_id | program_and_exec | simulation time |
| --- | --- | --- | --- |
| slow | PASS | PASS | 122 s |
| typ | PASS | PASS | 187 s |
| fast | PASS | PASS | 192 s |

(Plus about 2 minutes of compilation and annotation each; the three ran in
parallel with the lockstep runs.)

## Transaction-level lockstep (`tb_txn.sv`, 60 MHz)

| Corner | seed | transactions (quad) | reply words | reply bits | cycles | reply mismatches | pad mismatches | X cycles | per-cycle differences (info) | wall |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| slow | 1 | 454 (154) | 1,109 | 41,206 | 75,339 | 0 | 0 | 0 | 0 | 664 s |
| typ | 1 | 454 (154) | 1,109 | 41,206 | 75,339 | 0 | 0 | 0 | 0 | 1,020 s |
| fast | 1 | 454 (154) | 1,109 | 41,206 | 75,339 | 0 | 0 | 0 | 0 | 887 s |
| slow | 2 | 454 (154) | 1,091 | 40,628 | 76,332 | 0 | 0 | 0 | 0 | 608 s |
| typ | 2 | 454 (154) | 1,091 | 40,628 | 76,332 | 0 | 0 | 0 | 0 | 538 s |
| fast | 2 | 454 (154) | 1,091 | 40,628 | 76,332 | 0 | 0 | 0 | 0 | 587 s |

All six PASS. Seed 1: 5,030 value changes of `{uo[3:0], uio_out, uio_oe}`,
1,060 of `uo[6:4]`, 1,893 toggles of the UART pin, 4,128 of MISO, all equal
to the RTL's. With every input 3 ns after a clock edge, the netlist even
matches the RTL cycle for cycle (last column), which the check does not
require.

## Negative controls (slow corner, seed 1)

| Run | Result |
| --- | --- |
| clock at 100 MHz (10 ns) | **FAIL**: 115 reply mismatches, 6,061 pad sequence mismatches, X on the pads in 53,014 cycles (first at cycle 17,782) |
| every cell of one critical path at 2x its delay (SRAM of SM 0 and the 27 cells to FIFO latch `_49917_`, 60 MHz) | **FAIL**: 58 reply mismatches, 5,573 pad sequence mismatches, X in 56,325 cycles (first at cycle 19,015) |

So the bench catches a broken timing, and the SDF delays are what the
netlist runs with.
