# Notes (author6)

All three hand-ins build with `cargo build --offline`; each `#[program]`
carries a timing contract equal to the interval set the checker computes.

## sht1x

- 1 us steps (CLKDIV 59). SCK is a 1-bit side-set on GPIO 8, DATA is driven
  as a direction (SET/OUT pindirs on GPIO 0, output value 0 set by init()).
- Host word = command byte in bits 7:0: `mov osr, ~osr`, discard 24 bits,
  then `out pindirs, 1` MSB first (inverted, so a 1 releases DATA).
- Every SCK half is >= 3 us. Data changes 1 us after SCK falls; reads are
  sampled 2 us after SCK rises. DATA is released 1 us after the falling edge
  after bit 8 (open drain, so overlapping with the sensor's ACK is harmless).
- After the ACK clock: `wait` DATA high (sensor releases), then `wait` DATA
  low (measurement done), no timeout. Then 3 unrolled bytes, ACK driven on
  the 9th clock after MSB and LSB, released after CRC, SCK left low; one
  push of the 24 bits (ISR shifts left) = MSB<<16 | LSB<<8 | CRC.
- Doubts: the command ACK is clocked but not checked (no error word is
  defined); if a model never releases DATA after the ACK the program hangs.

## sle44xx

- 4 us steps (CLKDIV 239); every CLK half is >= 16 us. RST/CLK are a 2-bit
  side-set at GPIO 8 (bit 0 = RST, bit 1 = CLK); I/O is driven as a direction.
- Two TX words per operation: `pulses - 1` for the read phase, then a header
  (bit 0 = 1 for ATR; else the command bits inverted in bits 23:1).
- Command: start (CLK high with I/O released, I/O falls, CLK falls), 23 bits
  from the header, then bit 23 (data bit 7, forced 0) and the stop in the
  **same CLK pulse** (I/O low at the rising edge, released while CLK is
  high). So the card sees exactly 24 rising edges between start and stop.
  Main/protection reads send data byte 0.
- Read phase: Y+1 pulses, I/O sampled 8 us after each rising edge; ATR = 32
  pulses; read_main = (256-a)*8 + 1 pulses; protection = 33 pulses. RX: one
  byte per word (autopush 8, shift right), byte = word >> 24. The sample of
  the final "ends it" pulse stays in ISR and is cleared at the next
  operation (`mov isr, null`).
- Main doubt: whether the judge's card model expects the stop condition on
  a separate 25th CLK pulse (as many real reader libraries do) instead of
  inside the 24th pulse. I chose the in-pulse stop because TASKS.md says
  "24 bits, stop" and the result is exactly 24 clocked bits.

## unio

- 2.5 us steps (CLKDIV 149): a bit cell is 8 steps = 20.0 us exactly.
- Generic cell engine: each cell writes two half-bit directions from the TX
  FIFO (autopull) and samples the line at 1/4 and 3/4 (autopush, 32 samples
  = 16 cells a word). The host function builds the whole read: 0x55 + MAK 1 +
  NoSAK, 0xA0, 0x03, address high/low (each + MAK 1 + released SAK cell),
  then per data byte 8 released cells, MAK (1, 0 on the last), released SAK.
  Cells are padded with released cells to a multiple of 16, so OSR is
  always empty at the start of a read.
- Before the cells: line released 770 us (standby), then low 7.5 us (start
  header), and the first cell (bit 7 of 0x55 = 0, high first) releases it.
- bytes(): SAK = samples (low, high) at cells 19, 29, 39, 49 and after every
  data byte, else None; a data bit = second-half sample; stops at the MAK 0
  read back.
- Doubts: the standby pulse is a released (high) interval after an already
  idle-high line, not a low-to-high transition; the slave's timing is
  assumed aligned to our bit cells within +-5 us.

## Documentation

- docs/isa.md / architecture.md: which side-set bit goes to `side_base` is
  not stated (I assumed bit 0 -> side_base, as in programs/nes.rs comments).
- docs/frontend.md: the side value of an `if` jump goes on the condition,
  `if (x != 0).side(n)`; only `jmp_pin().delay(2)` is shown, and `#[side]`
  on an `if` is rejected. The parenthesised form had to be guessed.
- docs/frontend.md "Timing contracts": not said how a loop without events
  (counted delay) is measured: the walker counts one pass (here 15 steps),
  so that number must be in `steps` even with `data_dependent`.
- docs: whether an `EXEC` of `instr!(set(...))` on a state machine with
  side-set writes side value 0 to the SIDE pins (it should, the field is 0)
  is not stated; I relied on SCK/CLK/RST being low anyway at reset.
- TASKS.md (sle44xx): silent on whether the stop condition takes its own
  CLK pulse after bit 24 or sits in the 24th pulse, and on when the card
  samples command bits (assumed rising edge).
- TASKS.md (sht1x): no format for a missing ACK / timeout; nothing says
  whether the sensor releases DATA after the command ACK before signalling
  completion (assumed yes, per the Sensirion datasheet).
- TASKS.md (unio): "standby pulse: high for at least 600 us" does not say
  from when (after the last transaction, or a fresh low-to-high edge).

## Correction (sle44xx)

- What was wrong: the stop condition sat inside the 24th CLK pulse (I/O low
  at the rising edge, released while CLK was still high). The judge's sigrok
  decoder only counts a command bit once its CLK pulse is complete (falling
  edge), so it saw 23 bits and decoded "Command: 30 f0" instead of the
  3-byte "read main memory, addr f0". From then on it was out of step: it
  took the protection-read command and its data as more "Outgoing" bytes.
  (The card model itself answered correctly: the 16 main-memory bytes were
  right.)
- Change: bit 24 (data bit 7, still 0) now gets a full CLK pulse of its own;
  I/O stays low across the falling edge, and the stop is made on a separate
  25th CLK pulse (CLK rises with I/O low, I/O released while CLK is high,
  CLK falls), as real SLE 4442 readers do. All halves are still 16 us; the
  read phase, word formats and host functions are unchanged.
