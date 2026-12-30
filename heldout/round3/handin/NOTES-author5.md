# Notes (author5)

All three hand-ins build with `cargo build --offline`, and their timing contracts pass at compile time.

## cjtag

- Steps are 100 ns (CLKDIV 5). TCKC (GPIO 8) is the side-set pin and idles high; `init()` sets it high and sets GPIO 0's output value to 0. TMSC (GPIO 0) is open drain. The OUT and SET groups are GPIO 0, one pin each, and only its direction is switched. The IN group starts at GPIO 0.
- A TCKC cycle starts with the falling edge at step 0. TMSC is driven or released at step 1. TCKC rises at step 7, so each half lasts 700 ns. A TDO bit is sampled at step 6, about 150 ns before the rising edge, so it is the value the line holds at the edge.
- Word formats, LSB first:
  - `activate()` is one word. Bit 0 = 1 selects escape. Bits 12:1 are the TMSC directions of the 12 activation cycles (1 = drive low).
  - The escape makes 6 `set pindirs` edges 500 ns apart with TCKC high, waits 1.1 us, then TCKC falls and the 12 activation cycles start.
  - `scan()` sends one word per 13 pairs. Bit 0 = 0. Bits 4:1 hold k-1. Then come 2 bits per pair: nTDI (drive low when TDI = 1) and TMS (drive low when TMS = 0).
  - The program pushes one RX word per scan word. The k TDO bits sit at the top of that word (in_right): bit i is at position 32-k+i. `tdo()` takes them apart the same way.
- What I was unsure of:
  - Hand-over timing. I release TMSC one step (100 ns) after the falling edge that starts the TDO cycle, not on the same clock. This keeps a TMSC edge from coinciding with a TCKC edge, which a model might count as an escape edge. A judge that requires release on exactly the same clock would see 100 ns of overlap.
  - Between 13-pair words, and between scans, TCKC stays high for longer than 700 ns: 5 extra steps between words. The target keeps driving TDO during that time, so TMSC is stable.
  - After activation I keep driving TMSC low, since the last activation bit is 0, until the first nTDI cycle. This avoids a TMSC edge while TCKC is high.
  - At reset TCKC is low. `init()` raises it before the escape, which gives one rising edge before the escape.

## adns5020

- Steps are 250 ns (CLKDIV 14). Side-set uses 2 bits: bit 0 is SCLK (GPIO 8), bit 1 is NCS (GPIO 9). SDIO (GPIO 0) is open drain, driven through `out pindirs` / `set pindirs`, and read with `in pins`.
- SCLK spends 4 steps low and 4 steps high (500 kHz). We change SDIO 1 step after the falling edge. Read bits are sampled 1 step before the rising edge.
- Each host word is copied and inverted in OSR, so bits 15:8 (the address byte, with bit 7 as the write flag) go out first as directions. The flag is kept in Y.
- Read:
  - SDIO is released 1.25 us after the last address rising edge.
  - The first data falling edge comes 5 us after that rising edge.
  - The byte is shifted in MSB first and pushed. The RX word holds the byte in bits 7:0.
  - The next command's first falling edge comes at least 3 us later.
- Write: the data byte follows the address (SCLK stays high 1.5 us between them). SDIO is then released, and the next command's first falling edge comes 33 us after the last rising edge.
- `init()` runs two steps through EXEC: first NCS high with SCLK low, then SCLK high with NCS high. The program then takes NCS low (SCLK high) and waits 4 us before the first command. Without this, SCLK would rise from its reset level of 0 while NCS (also reset to 0) is already low, and the sensor could clock in a spurious bit.
- What I was unsure of:
  - That short NCS-high pulse during init. The sheet says "take NCS low before the first command"; NCS is in fact low from reset.
  - Whether a side-set field in an EXEC'd instruction drives the side pins. If it does not, SCLK simply rises at enable.
  - Sampling before the rising edge rather than after it.
  - How the 30 us / 1 us gaps are measured. I measure from the last rising edge to the next falling edge.
  - `write()` and `read()` are extra helpers; the task names no host functions.
  - The write gap is a loop on X, so the contract has `data_dependent`.

## j1850_pwm

- Steps are 1 us (CLKDIV 59). BUS+ and BUS- form the SET group (GPIO 8-9), so a single `set pins` switches both on the same clock: 0b01 is active, 0b10 is passive.
- `init()`, and also the first instruction of the program, make the bus passive. At reset both pins are 0, which leaves BUS- active.
- Word format: word 0 is the number of bits (CRC included) minus 1. The bits follow MSB first, from bit 31 of each word, with autopull and left shift. The next frame's explicit `pull` drops any leftover bits.
- Timing: SOF is 32 us active then 16 us passive. A bit is active 8 us (for a 1) or 16 us (for a 0), on a 24 us bit time. After the last bit the bus stays passive for 131 us before the next SOF can start.
- `crc8` (0x1D, init 0xFF, inverted) gives 0x4B for "123456789".
- What I was unsure of: whether the 72 us is counted from the end of the last bit time or from the last falling edge. Both are well covered either way. There is also a host-latency assumption: the first data word must reach the FIFO within about 54 us of the count word, because the SOF uses that time.

## Documentation

- docs/architecture.md and isa.md: they never say whether an instruction forced through `EXEC` drives its side-set field on the side pins, or how its delay field is treated while the state machine is disabled. I needed this for `init()` on side-set programs.
- docs/architecture.md: the mapping of side-set value bits to pins (bit 0 to `side_base`) is implied, never stated.
- crates/ferisc-core/src/timing.rs and docs/frontend.md: the walker counts the first instruction of the wrap loop as a side-set "event" when the program entry (side value None) reaches it. This added 3- and 4-step intervals that come from `pull` to my cjtag contract. Nothing documents this.
- docs/frontend.md: a delay loop (`for _ in 0..=x { nop }`) yields one iteration's interval plus `data_dependent`. The docs do not say that intervals across such a loop count only one pass.
- TASKS.md (adns5020): it names no host functions. It does not say whether NCS should start high, or whether the 30 us / 1 us gaps are measured from the last SCLK edge or from the end of the command.
- TASKS.md (cjtag): "release TMSC from the falling edge": it is unclear whether the release must happen on the same clock as the edge or may come shortly after. It also does not say whether TCKC may stay high (stopped) between scans, or whether TMSC must be released at idle.
- TASKS.md (j1850_pwm): it is unclear whether the 72 us passive gap is counted from the end of the last bit time or from the end of the last active phase.
- docs/architecture.md: "Pin writes become visible on the pads one system clock after the step" and the 2-flop input synchroniser are documented. Whether the GPIO 0-7 input (the pad, reading back a driven value) goes through the same synchroniser is only implied by "the general inputs".

## Correction (cjtag)

- What was wrong: in a TDO cycle the program released TMSC one step (100 ns) after the falling edge of TCKC that starts the cycle (`nop side 0`, then `set pindirs, 0`). When the preceding TMS bit was 0, the probe was still driving TMSC low for those 100 ns of the TDO bit, which the judge reported ("the probe drives TMSC at 108.73 us during a TDO bit"; the first TDO bit after a TMS = 0 cycle). This was the hand-over choice listed above as uncertain.
- What I changed (handin/src/cjtag.rs only): the TDO cycle now starts with `set(pindirs, 0).side(0).delay(5)`, so TMSC is released on the same step, and so the same system clock, as the falling edge; sampling stays at step 6 and every TCKC half stays 700 ns. The probe still drives the next nTDI bit one step after the falling edge that ends the TDO cycle. Word formats, CLKDIV, pins(), init() and the host functions are unchanged; `cargo build --offline` passes.
