# Held-out round 3: results

## The draw

- Sealing: pool, draw script and rules pushed in commit
  `6ba06060d3577b837683255bb5eaa72a2afaa467` (2026-12-29T02:57:49Z, pushed
  02:57:52Z) on branch `feat/heldout-3`.
- Seed: `c48635dafb9acf47732601f07cb14f3e09658d54`, the first commit of
  NixOS/nixpkgs with a committer date at or after 2026-12-29T03:30:00Z
  (committed 03:43:15Z), read from GitHub's commit search at 03:49Z and again
  at 04:02Z (same answer; at 03:36Z the index listed nothing after 03:11Z yet).
- `python3 draw.py c48635dafb9acf47732601f07cb14f3e09658d54`:

| # | Protocol | Judge |
| --- | --- | --- |
| 1 | IEEE-488 (GPIB) talker, 8 data lines and 3-wire handshake (`ieee488`) | sigrok ieee488 |
| 2 | Kansas City standard cassette FSK, 300 baud (`kansas_city`) | device model |
| 3 | Commodore 64 tape pulse encoding of a header block (`c64_tape`) | device model |
| 4 | Apple Desktop Bus talk and listen commands, host side (`adb`) | device model |
| 5 | Microchip UPDI break, SYNCH, LDCS and STCS, programmer side (`updi`) | device model |
| 6 | WS2801 RGB LED strip (`rgb_led_spi`) | sigrok rgb_led_spi |
| 7 | Sony LANC camera control, controller side (`lanc`) | device model |
| 8 | IEEE 1284 compatibility mode (Centronics), host side (`centronics`) | device model |
| 9 | Multiplexed seven-segment display drive (`seven_segment`) | sigrok seven_segment |
| 10 | MFM floppy track encoding with A1 sync marks (`mfm`) | device model |
| 11 | TI HDQ battery gauge register read, host side (`hdq`) | device model |
| 12 | ARM TPIU formatted trace frames over SWO (`arm_tpiu`) | sigrok arm_tpiu |
| 13 | IEEE 1149.7 compact JTAG, OScan1, probe side (`cjtag`) | sigrok cjtag |
| 14 | Avago ADNS-5020 3-wire serial port, host side (`adns5020`) | sigrok adns5020 |
| 15 | SAE J1850 PWM (41.6 kbit/s, two wires) frame, node transmitter (`j1850_pwm`) | device model |
| 16 | Sensirion SHT1x two-wire measurement read, host side (`sht1x`) | device model |
| 17 | SLE 4442 memory card, reader side (`sle44xx`) | sigrok sle44xx |
| 18 | Microchip UNI/O single-wire EEPROM read, master side (`unio`) | device model |

## Before the authors started

Task sheets, judges and references were committed and pushed in
`99b82f083a21a8dc83d0b005cbebcfe5feb0784f` (hashes in [SEAL.txt](SEAL.txt)); each of the 18 judges accepted
its reference and refused two or three broken copies of it. The authors
(six fresh AI agents, Claude, three protocols each, see
[README.md](README.md#before-the-authors-started)) worked in folders built
by [sandbox.sh](sandbox.sh): the documentation, the frontend crates and
their own task sheets, no RTL, no simulator, no tests. Each could compile
its program (which checks its timing contract) and nothing more. Two of
them wrote a rough model of a state machine from `docs/isa.md` to check
their own logic; neither model was the chip.

## First run: 13 of 18

Each hand-in ([handin/](handin/), as handed in) was run once by its judge
(`cargo test --test heldout3 handin_`, in the commit that added them):

| Protocol | Author | First run |
| --- | --- | --- |
| ieee488 | 1 | pass |
| kansas_city | 1 | **fail**: "a bit mixes 1200 and 2400 Hz" |
| c64_tape | 1 | pass |
| adb | 2 | pass |
| updi | 2 | pass |
| rgb_led_spi | 2 | pass |
| lanc | 3 | **fail**: "byte 0 bit 3: released 2.97 us before the bit ended" (judge error, below) |
| centronics | 3 | pass |
| seven_segment | 3 | pass |
| mfm | 4 | pass |
| hdq | 4 | pass |
| arm_tpiu | 4 | pass |
| cjtag | 5 | **fail**: "the probe drives TMSC at 108.73 us during a TDO bit" |
| adns5020 | 5 | pass |
| j1850_pwm | 5 | **fail**: "the bus stays active" (judge error, below) |
| sht1x | 6 | pass |
| sle44xx | 6 | **fail**: sigrok read "Command: 30 f0" for "read main memory, addr f0" |
| unio | 6 | pass |

## Judge errors (3), corrected after the first run

Each failure was traced before anything was corrected. Two of the five
first-run failures came from a judge error, and a third judge error showed
up while checking a correction. Each judge was corrected in a labelled
commit and checked again against its reference and its broken copies, and
the unchanged hand-in was run again.

- **LANC**: the sheet asks a 1 bit to be pulled "to no earlier than 10 us
  before it ends"; the sealed judge refused a release *later* than 10 us
  before the end, the reverse. The reference had been tuned to the judge.
  Corrected judge, reference and broken copy swapped (release 3.5 us before
  the end is right, 13 us before is wrong). The unchanged hand-in then
  passes the write checks and fails on what it reads (below).
- **J1850 PWM**: the judge recorded 1 ms after the last word was queued;
  the author packed a frame into 4 words, so all the words fit in the TX
  FIFO at once and the recording ended in the middle of the first frame.
  Recording lengthened to 4 ms: the unchanged hand-in **passes**.
- **cJTAG** (found by the corrected hand-in): the judge started recording
  after `init()`; a program whose `init()` takes TCKC high shows sigrok no
  rising edge before the escape, and the decoder never enters OScan1 (it
  then crashes). Recording now starts before loading.

With the judges corrected, **14 of 18** hand-ins passed as handed in.

## The four real failures, corrected by their authors

Each author got its judge's message and nothing else, in its own folder,
and corrected its file once ([handin/corrected/](handin/corrected/)).
All four then pass (`cargo test --test heldout3 corrected_`):

- **kansas_city**: a 1 was 8 *halves* of 2400 Hz and a 0 4 halves of 1200
  Hz (600 baud); the sheet says 8 and 4 *cycles*. Bits now 400 steps.
- **lanc**: the camera's bytes were timed from the rising edge that ends
  the start bit; when data bit 0 is a 1 the line stays low and that edge
  comes one bit later, so 0x11 read as 0x08. Now timed from the falling
  edge of the start bit.
- **cjtag**: TMSC was released one step (100 ns) after the TCKC falling
  edge that starts a TDO bit; the sheet says from that edge. Now released
  on the same step.
- **sle44xx**: the stop condition was inside the 24th CLK pulse, so the
  24th bit had no falling edge and sigrok's decoder saw 23 bits; the stop
  now takes a 25th pulse. The author had listed this as its main doubt; the
  sheet did not say (the judge's device model accepted both).

**Result: 13 of 18 on the first run by the sealed judges, 14 of 18 once the
judges' own errors were corrected, 18 of 18 after one correction each.**

## What the authors found missing or wrong in the documentation

Their full notes are in [handin/](handin/) (`NOTES-author1.md` to
`NOTES-author6.md`). Points raised by more than one author:

- Which side-set bit drives `side_base`, and whether an `EXEC`'s
  side-set drives the pins: not written.
- `if (cond).side(n)` for a side value on an `if` is not documented, and
  `#[side]` on an `if` is refused.
- The timing checker also counts intervals that never appear on the pins
  (one pass of an empty counted loop, a path from the program's start), and
  a gap listed in `after_wait` must also be in `steps`: not documented.
- Whether registers set by `EXEC` in `init()` survive enabling.
- Page-crossing jump errors show no listing.
- The task sheets were silent on: where several gaps are measured from
  (ADB no-answer window, J1850 72 us, ADNS gaps), the SLE 4442 stop pulse,
  whether LANC data bits stretch with the start bit, what to do on a
  missing SHT1x ACK, the UPDI echo, the TPIU padding of a partial frame;
  and the word-format sheets named no host functions (the judge builds
  those words itself from the stated format, which the sheets did not say).
