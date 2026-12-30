# Notes (author2)

All three hand-ins build (`cargo build --offline`, timing contracts checked).
`handin/examples/sim.rs` is my own rough step-level model of one state
machine (no synchroniser, no clocks, my reading of isa.md), used to check
waveforms and the host functions; it is not part of the hand-ins.

## adb

- 1 us steps (CLKDIV 59). GPIO 0 open drain: only `pindirs` is written;
  `init()` sets the output to 0 and releases the line.
- One TX word per transaction, MSB first: 9 inverted command+stop bits
  (direction = !bit), a Listen flag, and for a Listen 18 inverted
  start/data/stop bits and a trailing 1. One bit-cell loop serves both
  (pull low at 0, write the direction at 35, release at 65, cell 100).
  Attention 800, Sync 65, Listen start bit exactly 200 us after the stop
  bit's low part (checked by the contract walk and my model).
- Talk: polls the line (`jmp pin`) every 10 us from 42 to 342 us after the
  stop bit's low end; on a low, it times each following bit from its
  falling edge (`wait`) and samples it 50 us later, 16 data bits + stop bit.
  RX word: bit 17 = answered, bits 16:1 data, bit 0 stop sample; 0 = no
  answer. A Listen also pushes one word (0) so every transaction gives
  exactly one RX word. Then 462+ us of idle high before the next word.
- Doubts: no timeout inside the 17 data bits (a device that stops mid-word
  hangs the program). The poll window ends at 342 us, a bit past the
  300 us of the sheet (harmless unless the judge drives the line then). The
  program needed careful layout: the code spans two 32-word pages and there
  is one dead `jmp` left by the frontend's lowering.

## updi

- 0.5 us steps (CLKDIV 29), 20 steps a bit, exactly 100 kbit/s. Open drain
  on GPIO 0 via `pindirs`.
- Words: `...1` a frame (12 precomputed inverted line levels: start, 8 data,
  even parity, 2 stops); `..10` BREAK with a loop count (2000 steps low =
  1.000 ms, then 34.5 us high before anything else); `..00` receive one byte,
  bits 31:2 = wait timeout in steps (4000 = 200 bit times).
- Receive: `wait` for the start edge with `wait_timeout`, first sample 30
  steps later (middle of data bit 0), 11 samples (8 data, parity, 2 stops)
  pushed raw in bits 31:21; 0 on timeout. `received` checks even parity and
  both stop bits, `None` otherwise or on timeout.
- After a received byte the program is back waiting ~13 us before the
  device's earliest next start (2 bit times), and would drive the line no
  earlier than ~11 us after the device's nominal stop end.
- Doubts: the sheet does not say what the judge's device does when a
  command expects no answer, or whether it echoes; I assumed nothing. The
  second stop bit between consecutive sent frames is 12.5 us (idle
  stretch), I assumed that is fine for a UART decoder.

## rgb_led_spi

- 200 ns steps (CLKDIV 11). CLK by side-set on GPIO 9, DATA by `out pins`
  on GPIO 8, MSB first. Per bit: CLK falls, DATA changes one step later,
  CLK rises one step after that and stays high 2 steps: 800 ns period
  (1.25 MHz), halves of 400 ns. Between LEDs the low half is 1.4 us
  (period 1.8 us, 556 kHz). After a last-LED word CLK stays low ~548 us.
- Doubts: CLK frequency is not constant (1.25 MHz within an LED, 556 kHz
  across an LED boundary); both are in the 400 kHz to 2 MHz range. If the
  host is late with a word mid-frame, CLK simply stays low longer (a period
  above 2.5 us); at ~20 us per LED and a few-hundred-clock SPI access I
  expect the host to keep up. Bits 31:25 of the host word are discarded.

## Documentation

- TASKS.md, adb: "lows 30 to 70 us" for device cells does not say how a 1
  and a 0 are told apart; I assumed a threshold at 50 us after the fall.
- TASKS.md, adb: "If nothing goes low within 300 us after the stop bit" is
  measured from which point of the stop bit (end of its low part, or end of
  its cell)? I assumed the end of the low part, and poll a little longer.
- TASKS.md, adb/updi: how the judge decides that a transaction is over when
  it pushes no RX words (Listen; UPDI with `receive` = 0) is not said; I made
  every ADB transaction push exactly one word.
- TASKS.md, updi: whether the device echoes, and whether the host must
  leave a guard time before sending after the device's reply, are not said.
- TASKS.md, rgb_led_spi: whether "CLK between 400 kHz and 2 MHz" applies to
  each period or to the average is not said.
- docs/frontend.md: does not say that a jump's side value can not be given
  with `#[side(n)]` on an `if` (the macro asks for `(cond).side(n)`, with
  parentheses); the example uses `jmp_pin().delay(2)` only.
- docs/frontend.md: does not say how `if !jmp_pin() { break; }` inside a
  `loop` is lowered; it left an unreachable `jmp` that costs a word, which
  matters when code straddles a 32-word page (`jmp` page limit errors only
  show the addresses, not a listing, so layout is trial and error).
- docs/frontend.md, timing contracts: the walk counts paths that skip data-
  dependent loops (e.g. 64 steps for an 800-step Attention), so the contract
  has to list intervals that never happen on the pins; this is implied by
  timing.rs but not explained in the docs.
- docs/architecture.md / host-interface.md: the pull-up / open-drain
  behaviour of GPIO 0 to 7 on the judge's board is described only in
  TASKS.md; docs say nothing about pad pull-ups or rise time.
