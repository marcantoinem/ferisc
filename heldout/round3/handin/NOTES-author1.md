# Notes (author1)

## ieee488
- CLKDIV 59 (1 us steps). OUT group = GPIO 0..9 (DIO1..8, DAV, EOI), written
  whole by `mov pins`; SET group = GPIO 8 (DAV) alone so DAV moves without
  touching the data. `init()` drives GPIO 0..9 high (idle), then sets the
  directions of the OUT group (`mov osr, ~null; out pindirs, 10`).
- Loop: release everything (DIO/EOI high, DAV high), blocking `pull`, build the
  pin word in ISR (DIO = ~byte, bit 8 = DAV high, bit 9 = ~EOI flag), `wait 0
  gpio 9` (NDAC low), `wait 1 gpio 8` (NRFD high), put DIO+EOI out, 3 us
  later DAV low, `wait 1 gpio 9` (NDAC high), DAV high; DIO/EOI go back to
  idle one step (1 us) after DAV high, then the next byte.
- Unsure: the two conditions are checked one after the other (NDAC low, then
  NRFD high), not at the same instant; fine for a listener that follows the
  handshake. DIO is released between bytes even when the next byte is
  already queued (read "no byte to send" strictly). DAV and EOI are low
  (asserted) from reset until `init()` runs: unavoidable, uo_out resets to 0.
- Helper `word(byte, eoi)` added (not required).

## kansas_city
- CLKDIV 499 (500 clocks = 8.333 us a step): a 2400 Hz half is 25 steps and a
  1200 Hz half 50 steps, exact. Every bit starts with a rising edge and ends
  low; a 1 is 8 x 25 steps, a 0 is 4 x 50. All bookkeeping (next bit, frame
  set-up) sits in the last low half; every path from the last edge of a bit
  to the first of the next was counted to be the same (12 steps of overhead
  absorbed), not only accepted by the contract `steps = [25, 50]`.
- Frame boundary: `mov y, status`; if the TX FIFO has a word, build
  OSR = ones | byte << 1 | 0 (11 bits used: start, 8 data LSB first, 2 stop)
  and send 11 bits, else send a single mark bit and look again. The status
  test and the `pull noblock` are separate, but only the host adds words, so
  a non-empty FIFO stays non-empty.
- Unsure: the line is low until the first `set` (a few steps after enable).
  Helper `byte(b)` added (not required).

## c64_tape
- CLKDIV 479 (8 us steps): halves S 22, M 32, L 42 steps, exact; every
  branch's low and high halves were counted by hand (the contract
  `[22, 32, 42]` alone would also accept a 22/42 split).
- Word format: 16 pulse codes of 2 bits per word, first in the low bits:
  1 = S, 2 = M, 3 = L, 0 = no pulse (padding the last word). Autopull refills
  OSR; on an empty FIFO the `out` stalls during the high half, so the line
  stays high while nothing is queued. `init()` = `set pins, 1` (idle high).
- `block()`: 80 S leader pulses, countdown 0x89..0x81, data, XOR checksum,
  each byte = L M + 8 bits LSB first + parity (1 ^ xor of bits), bit 0 = S M,
  bit 1 = M S; then L S. Contract has `data_dependent` because the padding
  code loops without a pin event.
- Unsure: leader length (80 chosen; "at least 64"). The last pulse of a block
  (the S of the end marker) has no following falling edge until the next
  block, which the task seems to accept. Words for a block rely on the host
  keeping the FIFO fed (16 pulses, >= 5.6 ms, per word).

## Documentation
- TASKS.md "host functions the task names": ieee488 and kansas_city name none;
  I assumed the judge builds the words from the stated format itself.
- docs/isa.md, `in`: does not say explicitly that the data shifted in from a
  32-bit source (`in osr, n`, `in x, n`) is its low `n` bits (assumed, as on
  the RP2040; not stated for left shift either way).
- docs/isa.md/architecture.md: `mov pins, src` writes the OUT group, but it is
  not said which bits of the source go to the pins (assumed the low
  `out_count` bits, bit 0 to `out_base`).
- docs/isa.md, `mov ... status`: says nothing of when a host write becomes
  visible relative to `status` vs a following `pull` (I only rely on
  "non-empty stays non-empty").
- docs/frontend.md: the timing contract only checks the set of intervals, not
  which interval follows which, so it cannot catch a wrong low/high split;
  not a doc error, but worth saying in the contract section.
- docs/architecture.md: says outputs reset to 0, but not what a task should do
  about active-low outputs between reset and `init()` (uo pins cannot be
  released, only driven).

## Correction (kansas_city)
- Wrong: the bits were half as long as the sheet asks. "8 cycles of 2400 Hz"
  is 16 halves, not 8, and "4 cycles of 1200 Hz" is 8 halves, not 4; the
  hand-in sent 8 x 25 and 4 x 50 steps (1666.7 us, 600 baud), so a 300-baud
  bit window of the judge's demodulator held two of the hand-in's bits and
  mixed both tones ("a bit mixes 1200 and 2400 Hz at 40133.83 us").
- Changed: each bit is now 400 steps (3333.3 us): a 1 is 8 cycles of
  25+25 steps, a 0 is 4 cycles of 50+50, written as a `jmp x--` loop (X set
  to 6 or 2 after the bit is tested, X is free once `jmp !x` has branched)
  plus one unrolled last cycle, so the program stays in page 0 (33 words).
  The extra `set x` makes the inter-bit overhead 13 steps, taken from the
  last low half (`set pins, 0 [10]` + `jmp`, and `set pins, 0 [31]` +
  `nop [4]`); every half is still exactly 25 or 50 steps, and CLKDIV, pins,
  init, the frame logic and the word format (byte in bits 7:0) are unchanged.
