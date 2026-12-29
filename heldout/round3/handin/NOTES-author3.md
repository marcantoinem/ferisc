# Notes (author3)

All three hand-ins build with `cargo build --offline`. Each one's timing contract is the exact set of intervals the walker finds, and I checked that the macro really rejects a contract that is too narrow.

## lanc

- Step 1 us (`CLKDIV` 59). Everything is on GPIO 0: OUT (count 1) for `out pindirs`, SET (count 1), IN and `jmp_pin`. The output value stays 0, and `init` runs `set pindirs, 0` and `set pins, 0`. The line is only ever pulled by direction.
- Frame sync at every frame. The program needs the line high for 2112 steps without a break (polled every 2 steps with `jmp pin`). Inside a frame the line is high for at most about 1.26 ms (8 high bits plus a 400 us gap), and the gap after byte 7 is at least 5 ms. After sync it loops on "line low?" and on "TX FIFO not empty?" (`mov y, status`). A word taken before the start bit goes into that frame. A start bit with no word sends the program back to sync, so that frame is skipped.
- Each byte runs `wait high`, `wait low` (the start bit), then `wait high` (the end of the start bit), and is timed from that rising edge. Bytes 0 and 1: for each bit, `out pindirs, 1` at +4 us and `set pindirs, 0` at +100 us, with 104 us per bit. A 1 bit is pulled low from about start+4..5 us to end-4..3 us. A 0 bit never pulls. Bytes 2 and 3 are waited out (about 793 us, into bit 7) so that a low data bit is never taken for a start bit. Bytes 4 to 7 are sampled 52 us into each bit, shifted right into the ISR (32 bits, byte 4 ends up in bits 7:0), inverted (`mov isr, ~isr`), then `push noblock`.
- Host helpers: `command(byte0, byte1) -> u32` (`b0 | b1 << 8`) and `reply(word) -> [u8; 4]`.
- Doubts:
  - Data bits are timed as fixed 104 us from the end of the start bit. If the judge's camera stretches all bits, not just the start bit, to 100 or 108 us, bit 7 of bytes 0 and 1 drifts by up to 32 us and breaks the ±10 us window. I read "(100 to 108)" as applying to the start bit only.
  - A command only goes into a frame once the program has seen at least 2.1 ms of that frame's gap. A word queued while the sync is still counting waits for the next frame, which fits "after you took the word".
  - The task names no host functions, so the function names are my own guesses.

## centronics

- Step 0.5 us (`CLKDIV` 29). D0 to D7 are the OUT group at GPIO 0 (count 8), nStrobe is the SET group at GPIO 8, Busy and nAck are read with `wait gpio 8` and `wait gpio 9`, and `jmp_pin` = 9 (nAck). `init` runs `set pins, 1` (nStrobe high), `mov osr, ~null` and `out pindirs, 8` (data lines become outputs).
- Per byte: `pull`, then loop {`wait` Busy low; `jmp pin` if nAck is high, else wait again}. Then the data, nStrobe low 2 us after it, nStrobe high again after 2 us. Then `wait` nAck low, `wait` nAck high (+1 us). The data stay on the pins until the next byte, at least 4 us after nStrobe rises.
- Doubts:
  - nStrobe is 0 (the reset value) from reset until `init` runs. It cannot go high earlier.
  - Watching for nAck starts 2 us after nStrobe falls. If a printer model ended its nAck pulse less than 2 us after nStrobe fell (impossible if Busy rises at most 0.5 us after the fall and nAck pulses about 5 us around the end of Busy), the program would wait forever.
  - Host helpers: `byte(u8)` and `bytes(&[u8])`. The names are my guesses.

## seven_segment

- Step 1 us (`CLKDIV` 59). Segments are the OUT group at GPIO 0 (count 8). Selects are the SET group at GPIO 8 (count 4). The program starts with `mov osr, ~null; out pindirs, 8` (the segments become outputs), then a blocking `pull`, so all selects stay off until the first word.
- The program is fully unrolled (156 words, no jumps; the loop is the hardware wrap), so the contract pins exact values. Each select is on for exactly 1000 steps. All selects are off for exactly 30 steps between digits. The segments change 15 steps into the gap (after digit 3: 23 steps after select off and 7 steps before select 0 on).
- Before each digit 0 the program drains the TX FIFO with 8 × (`pull noblock; mov x, osr`) in a fixed 16 steps. The latest word queued is shown from that digit 0 on. An empty FIFO reloads the kept word from X.
- Doubts:
  - If two words arrive within one 4.12 ms round, only the later one is shown. That is my reading of "until another word arrives". A judge expecting every word to be shown for at least one round would disagree.
  - The host helper is `segments([u8; 4])`. The name is my guess.

## Documentation

- TASKS.md: each sheet asks for "the host functions the task names", but none of the three sheets names any. It only gives the word formats. I wrote helpers with names I made up and kept the exact word formats.
- TASKS.md, lanc: "start bit ... 104 us (100 to 108), followed by 8 data bits of 104 us each". It does not say whether the data bits follow the start bit's actual length (one camera clock) or are always 104 us. That decides whether a controller should measure the start bit. It is also silent on whether the camera releases the line exactly at bit boundaries.
- TASKS.md, seven_segment: "After a word arrives, show it from the next digit 0 on, until another word arrives" does not say what to do when several words arrive before the next digit 0: show each for one round, or show only the latest.
- TASKS.md, centronics: it does not say how soon after nStrobe falls nAck can pulse, or whether the 1 us data hold is checked against the next data change only. It also does not say whether nStrobe being 0 between reset and `init` is accepted.
- docs/isa.md, `pull` noblock: it says an empty FIFO "loads X into OSR" but not whether `osr_count` is cleared in that case. That did not matter here because nothing uses autopull.
- docs/frontend.md: `x = 7.delay(19)` does not work. An assignment takes its delay only as an attribute (`#[delay(19)] x = 7;`). The doc does say this, but only in a single sentence.
- docs/frontend.md / timing: an `after_wait` value must also be listed in `steps` (the walker counts a wait-to-event gap in both sets). The doc does not say so.
- docs/architecture.md: the input synchroniser is given for "the general inputs". It is not explicit whether the bidirectional `uio_in` pads (GPIO 0 to 7) go through the same two flops. I assumed yes; it does not change these designs.
- `Program::registers` takes `clkdiv: u16` while TASKS.md defines `CLKDIV` as a `u32` with a fraction. That is harmless here (no fraction is used).

## Correction (lanc)

- What was wrong: every byte was timed from the end of its start bit (`wait` low, then `wait` high). For the camera's bytes that edge is only visible when data bit 0 is a 0. When bit 0 is a 1 (low), the start bit and bit 0 make one low level, and the rising edge seen is the end of the last of the leading 1 bits. So 0x11 and 0x31 (bit 0 = 1) read one bit late as 0x08 and 0x18, and 0x13 read two bits late as 0x04. The program then ran into the next start bit and lost byte alignment for the rest of the frame (`0020c004`). Bytes 2 and 3 were skipped the same way and had the same flaw. The third command's reply (0x16, 0x36: bit 0 = 0) read right.
- What I changed: the camera's bytes 2 to 7 are now timed from the falling edge of their start bit. Bytes 2 and 3: wait about 880 us after the edge (inside bit 7 for start bits of 100 to 108 us), then for the line high. Bytes 4 to 7: bit k is sampled 156 + 104k us after the edge. Bytes 0 and 1 (ours) are still timed from the start bit's rising edge, because nobody pulls the line then. Their leading `wait` high moved to the end of each byte, so a start bit that falls just after the word is taken cannot be missed. The contract is now `steps = [2, 3, 4, 8, 96, 104, 156], after_wait = [3, 4, 156]`. CLKDIV, pins(), init(), the host word and the RX word are unchanged.
