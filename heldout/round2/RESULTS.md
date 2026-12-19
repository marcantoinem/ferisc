# Held-out round 2: results

## The draw

- Sealing: the pool and the rules were pushed in commit
  `978587cff4bf6aa06a8d405ea9612a18770705d6` (committed 2026-12-19T20:56:47Z,
  pushed 20:56:49Z) on branch `feat/heldout-2`. The branch was rebased on
  `master` afterwards, so the same files now sit in a commit with another
  hash; `pool.txt` and `draw.py` are unchanged (same SHA-256 as in the
  README).

- Seed: `cd967ebfea5ed70d34bf5d05497a7128a32788bd`, the first commit of
  NixOS/nixpkgs with a committer date at or after 2026-12-19T21:45:00Z
  (committed 21:48:08Z), read from GitHub's commit search at 21:58Z (at
  21:51Z the index did not list any commit after 21:37Z yet), and again at
  22:22Z with the same answer (the next commit listed is 21:48:46Z).
- `python3 draw.py cd967ebfea5ed70d34bf5d05497a7128a32788bd`:

| # | Protocol | sigrok decoder |
| --- | --- | --- |
| 1 | Maxim DS28EA00 1-Wire thermometer commands | `ds28ea00` |
| 2 | AVR in-system programming | `avr_isp` |
| 3 | 24xx I2C EEPROM page writes and reads | `eeprom24xx` |
| 4 | NXP SIPI transactions over LFAST | `sipi` (on `lfast`) |
| 5 | STM32 JTAG debug and boundary scan | `jtag_stm32` |
| 6 | Xicor X2444M serial NOVRAM | `x2444m` |
| 7 | Zilog Z80 CPU bus cycles | `z80` |
| 8 | 93xx Microwire EEPROM write, erase and read | `eeprom93xx` |

## Results

Written on branch `feat/heldout-2` after the draw, with no change to the
RTL (`src/` untouched), the frontend or the harness: new programs and host
helpers in `crates/ferisc/src/programs/`, one test per protocol in
`tests/heldout2.rs`, run on the whole-chip simulation (Verilator) and
judged by sigrok-cli on the recorded pads.

**8 of 8 written and read exactly by sigrok.** Each test asserts the
decoder's whole list of annotations, warnings included, and also checks
the device model's own view (what was stored, what came back).

| # | Protocol | Program (words) | What sigrok reads | Result |
| --- | --- | --- | --- | --- |
| 1 | DS28EA00 | `onewire::controller` (26) | over `onewire_link` and `onewire_network`: 6 resets with presence, the ROM code (Read ROM, then Match ROM), Convert T and its status bytes `0x00 0xf0 0xff` while the device converts, Write Scratchpad (TH, TL, configuration), the 9 scratchpad bytes with their CRC, Read Power Mode | pass |
| 2 | AVR ISP | `spi::master` (2) + host helpers `avr_isp` | Programming enable, signature `1e 95 0f` (`Device: Atmel ATmega328P`), the fuse and lock bytes, chip erase, page load, page write, flash and EEPROM reads, no echo warning | pass |
| 3 | 24xx EEPROM | `i2c::controller` (29) | on an ST M24C02: byte write, page write, random read, sequential random read, current address read; ACK polling while the part is busy | pass |
| 4 | SIPI over LFAST | `parallel::out` (1) + host helpers `lfast` | 6 LFAST frames: 4-byte write, read, read answer, trigger, JTAG ID read, all `CRC OK`; then a frame with a broken CRC, which the decoder reports (`CRC mismatch`) | pass |
| 5 | STM32 JTAG | `jtag::probe` (6) + host helpers `jtag::scan`, `jtag::arm_dp` | the two-TAP chain of an STM32F103: Cortex-M3 IDCODE `0x3ba00477` (ARM Ltd., JTAG-DP), DPACC power-up through CTRL/STAT, AP IDR `0x24770011`, CSW, TAR, a DRW write and read back through RDBUFF, every ACK OK, BYPASS | pass |
| 6 | X2444M | `microwire::master` (8, new) + host helpers `x2444m` | RCL, WREN, writes, reads, STO, a write after STO, RCL bringing the stored word back, WRDS, SLEEP | pass |
| 7 | Z80 bus | `z80::bus` (7, new) | 15 bus cycles disassembled: `LD A,42h`, `OUT (10h),A`, `LD (8000h),A`, `IN A,(20h)` (the port answers `5A`), `HALT`, `NOP` | pass |
| 8 | 93xx EEPROM | `microwire::master` (8, new) | on a 93C46: write enable, two writes, reads, erase, write disable, a write the part refuses (the old word reads back) | pass |

    nix develop .#sim -c cargo test --test heldout2

### What it took, and the limits found

- No protocol needed the RTL. Two new programs: `z80::bus` (7 words: one
  bus cycle per host word, the data bus on GPIO 0 to 7 turned around for
  reads) and `microwire::master` (8 words: SK and CS on side-set, any
  frame length up to 32 bits, DO read on each rising edge of SK). The
  others reuse generic programs with new host helpers: AVR ISP commands,
  LFAST frames and SIPI transactions with their CRC, JTAG scans and ARM
  debug port accesses, X2444M instructions.
- Both new programs have timing contracts checked at compile time; the
  first contract written for `microwire::master` was refused by the macro
  (a 3-step interval it did not list), which is how it was found.
- First runs: the device models needed fixes, not the programs (an I2C
  EEPROM that counted the SCL fall after START as a bit, a 93C46 model
  reading the command one bit off, an AVR test that read the RX FIFO too
  late and stalled the program).
- Decoder limits, worked around in the tests and listed here: `jtag_stm32`
  decodes only the first DR scan after each IR scan, so every access is
  preceded by its IR scan (a real probe would keep the instruction);
  `ds28ea00` only follows function commands after Read ROM or Match ROM,
  not Skip ROM (the chip model answers Skip ROM, checked by the test
  alone), and prints Write Scratchpad and Read Power Mode bytes as `TODO`;
  `eeprom24xx` shows ACK polling as "no reply" warnings, and warns that a
  page write crossed a page boundary where the part wraps inside its page
  (as the test checks on the model's memory).
- Pool slip: the pool was meant to hold protocols with no ferisc program.
  The 93C46 already had a read test through `spi::master_mode` (Microwire
  frames, never judged by sigrok's `eeprom93xx`), and DS28EA00, 24xx EEPROMs
  and STM32 JTAG run on the existing 1-Wire, I2C and JTAG programs: for
  those four the new part is the device-level protocol and the judge.
- Limits, not tested here: LFAST runs at 3.75 Mbit/s here (16 clocks a
  bit; LFAST low speed is 5 Mbit/s, which `parallel::out` reaches with 12
  clocks a bit; the 320 Mbit/s high-speed mode is out of reach); the Z80
  bus has no address lines in the test (the decoder does not need them;
  16 more pins would need a second state machine or an external latch);
  the STM32 boundary-scan TAP is only used in BYPASS.
