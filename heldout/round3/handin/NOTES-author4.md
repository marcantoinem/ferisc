# Notes (author4)

All three hand-ins build with `cargo build --offline`; their timing
contracts are checked at compile time. With no simulator of the chip, I
wrote a small step-level model of one state machine from docs/isa.md as a
throwaway example (now deleted). I ran each program in it against a
decoder or device model I wrote myself. That catches my own logic and
timing mistakes. It does not catch a misreading of the docs.

## mfm

- `CLKDIV` 4: 5 clocks a step, so 12 steps per 1 us cell. A pulse is 3
  steps (250 ns exactly). Every edge is on an exact grid with no jitter.
  Write data is the side-set pin, GPIO 8.
- Y holds the previous data bit. The low part of each data cell does three
  things: it fetches the next bit (`out x, 1`, MSB first, OSR shifting
  left), and at a word boundary it takes the next word, then it jumps to
  one of three 2-cell blocks: `01`, `00` or `10`. Every path is padded to
  the 12-step grid.
- At a word boundary the program runs `mov x, isr` then `pull noblock`. An
  empty FIFO then loads X, which holds the gap byte 0x4E, put in ISR by
  `init()` through EXEC. So the filler costs no branch.
- Bit 8 of a word runs a fixed sequence for the 0x4489 cells, then
  continues as after a 1. Bits 7:0 of a sync word are ignored, so 0x100
  and 0x1A1 both work.
- Before the first word, the program polls `mov y, status` with the line
  low. Y is then 0.
- The program is exactly 32 words, which is one page.
- Unsure: the "previous bit" before the very first byte is not specified.
  I use 0, so a first byte that starts with 0 begins with a clock pulse.
  The 0x4E filler is decided about 0.6 us before the byte ends. A word that
  arrives in that window waits one byte.

## hdq

- `CLKDIV` 299: 5 us steps. GPIO 0 is SET, OUT and IN. `init()` sets the
  output value to 0 and releases the line.
- Each command:
  - Break: 260 us low, then 70 us high.
  - Bits: a fall every 210 us, low 40 us for a 1 and 115 us for a 0.
  - Encoding: OSR holds the inverted word, and `out pindirs, 1` at 40 us
    keeps the line low for a 0.
  - Length: 8 bits for a read, 16 for a write (bit 7 of the word goes to
    Y).
- A read starts watching the line 155 us after the falling edge of its
  R/W bit. The gauge answers 190 us after it at the earliest. For each
  bit, the program waits for high, then for a fall, and samples 65 to
  70 us later; the valid window is 50 to 80 us.
- RX word: the byte in bits 7:0, upper bits 0.
- Each command (the first included) waits for the line to be high, then
  waits 300 us before its break.
- TASKS names no host function. The judge presumably queues raw words. I
  added `read(address)` and `write(address, data)` helpers that build
  them.
- Unsure: there is no timeout if the gauge never answers. The program
  would wait forever.

## arm_tpiu

- `CLKDIV` 5: 6 clocks a step, so 10 steps per bit (1 us exactly). Bytes
  go back to back with no idle time at all.
- The program sends 16 bytes per frame (4 words, autopull, LSB first). At
  each frame boundary it checks `mov x, status`:
  - a word is waiting: send a frame;
  - otherwise: send a sync packet `FF FF FF 7F` (ISR = 0x7FFFFFFF, built
    at start).
  It starts with a sync packet. `init()` drives the line high before the
  program is enabled.
- `frames()` builds the TPIU frames on the host side:
  - Each frame starts with an ID byte, so it does not depend on ID state
    across sync packets.
  - When the next byte's ID differs from the current one, the program
    uses the "change after the next byte" aux bit.
  - The last frame is padded with ID 0 (null source) data.
  - Words are the frame bytes in order, little-endian.
- Unsure:
  - Whether the judge's decoder drops ID 0 padding.
  - Whether it accepts a redundant ID byte at every frame start.
  - My reading of the aux bit for an ID byte: 1 means the new ID takes
    effect after the following byte. I wrote this from memory of the ARM
    spec; docs/ does not cover it.
  - A host that falls behind in the middle of a frame would stretch a
    start bit. This assumes the host keeps the FIFO fed, as TASKS says it
    does.

## Documentation

- frontend.md ("Control flow") says that a jump landing on an
  unconditional jump goes straight to its destination. In my first MFM
  draft this did not happen: `if (x == 0) {}` inside the then-branch of an
  `if/else` produced `jmp !x` to the synthetic `jmp end`, which cost an
  extra step on that path. I rewrote it with labelled blocks and `break`.
- frontend.md does not say that an `if` whose taken branch is a lone
  `break`/`continue` becomes a single conditional jump. I found this in
  `compile.rs` (`lone_jump`), and it is what makes exact timing possible.
  It also does not say that `#[side]`/`#[delay]` can go on `continue`
  (ws2812.rs shows it).
- Timing walker (frontend.md, "Timing contracts", and timing.rs): if the
  first instruction is on a loop, such as a start-up poll loop, it counts
  as an event (a side-set change from "no value"). Intervals are then
  measured from program start. This is not documented. I worked around it
  with a leading `nop`.
- isa.md / host-interface.md do not say whether registers set by EXEC
  before enabling (ISR, X) are kept when the state machine is enabled. I
  assume they are, since only a restart clears them. TASKS gives the order
  init → CLKDIV → enable, with no restart.
- There is no way to wait on the TX FIFO. `mov status` and polling are the
  only test, and this is not discussed for "idle until the first word"
  programs.
- TASKS, mfm:
  - It does not say the initial "previous bit".
  - It does not say what bits 7:0 hold in a sync word.
  - It does not say how late a word may arrive and still count as
    "waiting when a byte ends".
- TASKS, hdq:
  - It names no host function, but says "the judge calls them". I could
    not tell whether raw words are expected.
  - The position of the byte in the RX word is unstated (I used bits 7:0).
  - It does not say what happens when the gauge does not answer.
- TASKS, arm_tpiu:
  - It is silent on padding of a partial last frame.
  - It is silent on whether ID state carries across sync packets.
  - It does not give the aux-bit polarity; it refers to the ARM spec,
    which is not in docs/.
