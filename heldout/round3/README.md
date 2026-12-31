# Held-out round 3: protocols written by authors who never see the chip

Rounds [1](../README.md) and [2](../round2/README.md) asked whether the frozen
chip can do a protocol nobody prepared. This round also asks whether someone
else can program it from the documentation alone: the programs are written by
AI agents that get the documentation and the Rust frontend, and nothing else.
This file and the pool are public before the draw.

## Rules (fixed before the draw)

- **Frozen**: the RTL (`src/`), the frontend and the timing checker
  (`crates/`). Nothing in the pool has a ferisc program, and none of it is
  written or prototyped before the draw.
- **Pool**: [`pool.txt`](pool.txt), 36 protocols, each with the role the chip
  plays and how it will be judged: a sigrok decoder (all 18 checked to load in
  the sigrok of `nix develop .#sim` before sealing) or a device model.
  `sha256(pool.txt) = 648485c1807af0818cb89e4af18bdb1db1e6e9ca3c58a9c6196e943c5ad65ec3`.
- **Seed**: the full SHA-1 of the first commit on the default branch of
  [NixOS/nixpkgs](https://github.com/NixOS/nixpkgs) whose committer date is
  at or after **2026-12-29T03:30:00Z**, as listed by GitHub's commit search
  (`repo:NixOS/nixpkgs committer-date:>=2026-12-29T03:30:00Z`, sorted by
  committer date, ascending; on a tie, the smallest SHA), read twice at least
  10 minutes apart. This file is pushed before that time. (The drand beacon
  used by others is not reachable from the machine that runs this round.)
- **Draw**: `python3 draw.py <seed>`: draw i takes `sha256("<seed>:<i>")`
  modulo the protocols left; the first **18** draws are the round.
  `sha256(draw.py) = b102578b4043b5edf6557b9127259de4513bf9e3236c5840b4aee45ecc7ee358`.
- **The judges come first.** For each drawn protocol a task sheet (pins, what
  the host queues and what it must get back, the timing the other side
  accepts) and a judge are written before any author starts. A judge is a
  whole-chip test (Verilator, programs loaded and FIFOs served through the
  SPI port) whose recorded pins are read by the sigrok decoder named in the
  pool, or by a device model with timing limits, or both. Each judge is
  checked to accept a reference program and to reject broken copies of it.
  The task sheets and the SHA-256 of the judge files are committed before the
  authors start. The reference programs are kept out of the authors' reach.
- **The authors** are AI agents (Claude), started for this round with no
  memory of it, six of them with three protocols each. Each gets a folder with
  `docs/`, the `crates/` of the frontend (with `crates/ferisc/src/programs/`
  as examples, and the compile-time timing checker) and its three task
  sheets. They do not get `src/` (the RTL), `tests/`, the simulator,
  `heldout/`, the judges, the references or each other's work. There is no
  model of the chip to run: an author can compile its program, check its
  timing contract and read the documentation, nothing more. Each hand-in is
  one Rust file per protocol with a `#[program]` of the author's own (the
  library's programs may be read as examples, not called).
- **Scoring**: each hand-in is run once by its judge. That first result is
  the score. A program that fails may then be corrected with the judge's
  message in hand; it is listed as corrected, with what was wrong. The
  authors are also asked where the documentation was wrong, unclear or
  silent; their notes are published.
- **All results are published** in `RESULTS.md`, the failures included.

## Before the authors started

- **Task sheets and judges**: [`TASKS.md`](TASKS.md) and `tests/heldout3.rs`
  with `tests/heldout3/*.rs`, one judge per protocol; each accepts its
  reference (`tests/heldout3/reference/`) and refuses two or three broken
  copies of it (`cargo test --test heldout3 judge_`, 18 of 18 in the sealing
  commit). Their SHA-256 are in [`SEAL.txt`](SEAL.txt).
  **Added on 30 December 2026, after the round**: the test harness became
  the crate `crates/ferisc-harness`, and these files moved to its `tests/`.
  Three judges were corrected after the first run ([`RESULTS.md`](RESULTS.md)).
  Where a judge calls the harness, the call has the harness's new name
  (`h.external = ..` is `h.set_external(..)`, `h.chip` is `h.chip()`), so
  the hashes no longer match the files of today: they are those of the
  sealing commit, which `scripts/replay.sh` checks in the Git history.
- **Sheet changes while the judges were written** (all before sealing): the
  ADB, UPDI and UNI/O sheets first fixed the host word and RX word formats;
  they now name host functions instead, with formats left to the author, as
  the other sheets with replies do (a reference that fits the fixed formats
  in 32 instructions could not be found for ADB and UNI/O; UPDI needed the
  parity check on the host). The ARM TPIU sheet gained the 5 us idle limit
  (sigrok's decoder starts a frame over after a pause), and the common part
  says that `init()` runs at full speed before `CLKDIV` is written (with a
  slow divider an `EXEC` waits for the next step and the next `EXEC`
  replaces it).
- **Authors**: draws 1 to 3 go to author 1, 4 to 6 to author 2, and so on:
  1 `ieee488`, `kansas_city`, `c64_tape`; 2 `adb`, `updi`, `rgb_led_spi`;
  3 `lanc`, `centronics`, `seven_segment`; 4 `mfm`, `hdq`, `arm_tpiu`;
  5 `cjtag`, `adns5020`, `j1850_pwm`; 6 `sht1x`, `sle44xx`, `unio`.
