# Held-out round: results

## The draw

- Seed: `4407e2a2e8805ccbadb3b7210f96211e7644140d`, the first commit of
  NixOS/nixpkgs with a committer date at or after 2026-12-13T16:15:00Z
  (committed 16:18:57Z), read from GitHub's commit search at 16:26Z and
  again at 16:35Z (same answer).
- `python3 draw.py 4407e2a2e8805ccbadb3b7210f96211e7644140d`:

| # | Protocol | sigrok decoder |
| --- | --- | --- |
| 1 | PJON PJDL single-wire link | `pjdl` |
| 2 | Atmel AVR PDI programming and debug interface | `avr_pdi` |
| 3 | TI SDQ single-wire | `sdq` |
| 4 | Siemens SDA 2506 serial EEPROM | `sda2506` |
| 5 | EM4305 RFID tag downlink | `em4305` |
| 6 | Gray-code absolute encoder | `graycode` |
| 7 | Digital caliper output | `caliper` |
| 8 | Atmel T55x7 RFID tag downlink | `t55xx` |

## Results

Written on branch `feat/heldout` after the draw (16:35Z to 17:00Z), with
no change to the RTL (`src/` untouched) and none to the frontend or the
harness: new programs and host helpers in `crates/ferisc/src/programs/`,
one test per protocol in `tests/heldout.rs`, run on the whole-chip
simulation (Verilator) and judged by sigrok-cli on the recorded pads.

**8 of 8 written and read exactly by sigrok.**

| # | Protocol | Program (words) | What sigrok reads | Result |
| --- | --- | --- | --- | --- |
| 1 | PJDL | `pjdl::tx` (19) | two frames, mode 1 timing (44 us bits, 116 us pads) at a real 1 Msample/s: `INIT 2a 05 48 69 00`, `INIT 01 ff 80`, no sync loss | pass |
| 2 | AVR PDI | `pdi::programmer` (7) | `KEY` + NVM key, `STCS reset 0x59`, `STS 0x010001ca 0x43`, no parity or stop error | pass |
| 3 | SDQ | `sdq::tx` (4) | a break, then 6 bytes at 98,425 bit/s | pass |
| 4 | SDA 2506 | `sda2506::writer` (11) | `Write to 12: A5`, `Write to 7F: 00`, `Erase: 40`, no warning | pass |
| 5 | EM4305 | `rfid::field` (6) | write word, address 5, data 0x12345678, every row parity, column parity, stop bit | pass |
| 6 | Gray code | `parallel::out` (1) | every count of two turns forward and one back (48 positions), turns +0, +1, +2 | pass |
| 7 | Caliper | `caliper::tx` (4) | `12.34mm`, `-5.67mm`, `0.0mm`, `320.0mm`, `1.25in`, no warning | pass |
| 8 | T55x7 | `rfid::field` (6) | opcode 10, lock 0, data DEADBEEF, block 3 | pass |

    nix develop .#sim -c cargo test --test heldout

### What it took, and the limits found

- No protocol needed the RTL. Six needed a new program (4 to 19 words);
  Gray code needed none (`parallel::out` plays the codes); T55x7 and
  EM4305 share one program, a 125 kHz field cut by gaps whose lengths the
  host lists.
- First runs: 5 of 8 read at once. The caliper expectation was in the
  wrong text format (test fix). SDA 2506 did not build: with a side-set pin
  an instruction has at most 15 steps of delay, and the busy wait asked for
  31 (now 16 steps a turn). EM4305 decoded nothing: the decoder counts the
  field before the first field stop as data unless it lasts more than 300
  field clocks (the test field now starts with 3.2 ms of carrier).
- Timing contracts (`tests/timing_contracts.rs`) found two timing flaws
  that sigrok tolerated, both fixed in the programs: the last data bit of a
  PJDL frame was 12 steps instead of 11 (an extra jump on the way out), and
  PDI_CLK had a high phase 2 steps longer between frames (now one period
  throughout, as PDI needs). Every new program now has a contract checked
  for every parameter value it accepts.
- Limits, not tested here: the SDA 2506 read command, a PJDL receiver and
  PJDL modes 2 to 4 (other step counts), the tag-to-reader direction of
  both RFID chips (it is the EM4100-style Manchester stream that
  `manchester::rx` already reads), PDI reads (the target answers on the
  same line; the programmer only sends).
