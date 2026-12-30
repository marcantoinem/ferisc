# Line coder

Each state machine has a line coder: a small block between its shift
registers and its pins that does the per-bit work of serial links, which a
few instructions per bit cannot do at full rate. It is what lets CAN, USB,
HDLC, MIL-STD-1553B and 10BASE-T run as programs. It is not tied to any of
them: stuffing rule, code, CRC polynomial and bit period are all fields.

| Function | Field (`CODECTRL[n]`, host `0x48 + n`) | Used by |
| --- | --- | --- |
| Transmit coded bits | `[0]` `tx_code` | CAN, USB, HDLC, 1553, Ethernet |
| Receive coded bits | `[1]` `rx_code` | CAN, USB, 1553, Ethernet |
| NRZI | `[2]` `nrzi` | USB |
| Stuffing rule | `[3]` `stuff_ones`, `[6:4]` `stuff_len` | CAN (equal levels), USB and HDLC (ones) |
| Clock recovery | `[7]` `resync` | every receiver |
| Bit period | `[12:8]` `bit_steps` (steps minus one) | all |
| Manchester | `[13]` `manchester` | 10BASE-T, 1553, DALI, RC5 |
| CRC polynomial | `CRCPOLY[n]` (host `0x50 + n`), 1 to 32 bits | CRC-5/15/16/17/21/24/32/32C... |

The coder is off after reset; the frontend fills these fields from the
`coder(...)` option of a program ([frontend.md](frontend.md#state-machine-setup)).
The reference model of every rule below is `crates/ferisc-harness/src/line/`, and
`crates/ferisc-harness/tests/coder.rs` checks the chip against it.

## How it works

Each state machine has a line coder for the serial protocols that cannot be
written with shifts alone: it inserts and removes stuff bits, codes NRZI or
Manchester, drives a differential pair, keeps a CRC and can follow the
transmitter's clock on reception. It is off after reset and is
configured with `CODECTRL`:

| Field | Meaning |
| --- | --- |
| `tx_code` | `out pins` sends coded bits |
| `rx_code` | `in pins` receives coded bits |
| `nrzi` | A zero toggles the line, a one keeps it (USB) |
| `stuff_len` | Run length that calls for a stuff bit; 0 turns stuffing off |
| `stuff_ones` | 0: a run of equal line levels takes a bit of the opposite level (CAN). 1: a run of ones takes a zero (USB, HDLC) |
| `resync` | With `rx_code`: every edge of the first IN pin moves the next sample to the middle of the period that starts with it |
| `manchester` | Manchester code (IEEE 802.3, 10BASE-T, DALI, RC5): each bit is two half periods, its complement then itself. `bit_steps` is then half a bit; `nrzi` and stuffing are ignored |
| `bit_steps` | Bit period in steps, minus one |

The CRC polynomial has a register of its own, `CRCPOLY[n]` (host register
`0x50 + n`): any polynomial of 1 to 32 bits, without its leading term,
top-aligned (most significant coefficient in bit 31). It is `0x04C11DB7`
after reset, the CRC-32 of IEEE 802.3 (Ethernet FCS, zip, HDLC-32). CRC-32C
is `0x1EDC6F41`, CRC-17 of CAN FD `0x1685B << 15`, CRC-16 of USB
`0x8005 << 16`, CRC-15 of CAN `0x4599 << 17`. The frontend has two ways to
give it:

| Frontend field | Meaning |
|---|---|
| `crc_poly` | Polynomial of up to 16 bits, most significant coefficient in bit 15: the top half of `CRCPOLY`. CRC-15 of CAN is `0x4599 << 1` |
| `crc32`, `crc_poly32` | Polynomial of up to 32 bits, the whole of `CRCPOLY`; IEEE 802.3 when `crc_poly32` is left out |

With `tx_code` or `rx_code` set, three instructions become line operations:

- `out pins, 1` (with `tx_code`) takes the next `OSR` bit, codes it and
  drives the level on the first pin of the OUT group and its complement on
  the second, so `out_count = 2` gives a differential pair.
- `in pins, 1` (with `rx_code`) samples the first IN pin, decodes it and
  shifts the data bit into `ISR`.
- `set pins, v` writes a raw level, for the parts of a frame that are not
  coded (delimiters, end of packet, flags). It then tells the coder that
  the line is at bit 0 of `v` and that the run starts over. A receiver uses
  it the same way with an empty SET group.

A line operation waits until a whole bit period has passed since the
previous one. The instructions between two of them (loop counters, FIFO
access, CRC handling) therefore do not move the bit edges, as long as they
fit in the period; no delay balancing is needed. The first line operation
after a restart, or after a pause longer than a bit, runs at once.

When a stuff bit is due, the next line operation first spends one bit
period on it: a transmitter drives it, a receiver checks it and drops it.
The program does not see that period, so bit counters and autopull work as
on an unstuffed stream. Because `set pins` is a line operation too, a
stuff bit that is due after the last data bit still goes out before the
delimiter that follows. A received stuff bit with the wrong level sets IRQ
flag `4 + n` for state machine `n`, which the program can test with
`jmp pin` and `jmp_irq`.

## Resync

A receiver without `resync` takes its samples a whole bit period apart from
the first one, so a transmitter whose clock differs by a few percent moves
the sample point out of the bit within a long frame. With `resync`, every
edge of the first IN pin reloads the bit timer to just under half a period,
so the next sample lands in the middle of the bit whatever the drift since
the previous edge. Stuffing guarantees an edge every few bits (6 for CAN,
7 for USB), and Manchester has one in every bit, which keeps the error from
adding up. The edge that starts a frame, waited for with `wait`, sets the
first sample point too. An edge seen on the very step of a sample means the
sample came at the start of its period (a transmitter a little slower than
the receiver): the next sample then comes one step later than usual, so the
following edge falls between two samples and centres them again. This
matters when a period is only a few steps, as in 10BASE-T (3 steps per half
bit).

## Manchester

With `manchester`, a sent bit is the complement of the bit for half a bit
period, then the bit itself: a one is a rising edge in the middle of the
bit, a zero a falling edge. `out pins, 1` drives the first half; the second
half is driven by the next line operation before its own, like a stuff bit,
so a frame ends with `set pins` to send the second half of its last bit
before the idle level. A receiver's `in pins, 1` samples the first half in
a period of its own, then the second half, which is the bit; two equal
halves (no transition in the middle) set IRQ flag `4 + n`. Use `resync` on
reception: the transition in every bit keeps the samples centred. A state
machine codes Manchester in one direction at a time.

## CRC

Every coded data bit, sent or received, also steps the CRC. Stuff bits and
raw levels do not.

- `mov crc, source` loads the CRC, for example `mov crc, null` or
  `mov crc, ~null`. It takes the value from the position described below,
  and only the bits the CRC uses: from the top down to the lowest term of
  the polynomial (bit 27 for a CRC-5, bit 15 for a CRC-17).
  The bits below stay 0, so they never shift up into the CRC.
- `mov destination, crc` reads it in the order `out` will send it, highest
  coefficient first: in bits 31 to 16 when `OSR` shifts left, bit-reversed
  in bits 15 to 0 when it shifts right (the whole word, plain or reversed,
  for a CRC of more than 16 bits). `mov osr, ~crc` gives the inverted CRC of USB and HDLC. A
  receiver that runs the received CRC through the coder can test the
  remainder with `mov x, crc`.
- Ethernet FCS: `CRCPOLY` as after reset (`crc32` in the frontend), bytes sent LSB first (`OSR` shifting right),
  `mov crc, ~null` after the SFD, `mov osr, ~crc` then 32 `out pins, 1`
  after the data. A receiver that also runs the FCS through the coder ends
  with the residue `0xC704DD7B`, which `mov` reads bit-reversed
  (`0xDEBB20E3`) when shifting right.

The transmit and receive directions of one state machine share the coder
state, so a link normally uses one state machine per direction. Restarting
the state machine clears the state and keeps `CODECTRL`.

`ferisc::programs` (in `crates/ferisc/src/programs/`, written with the Rust
frontend of [frontend.md](frontend.md)) holds complete programs (see [programs.md](programs.md)). Those that use
the coder are a CAN node whose receiver checks the CRC and acknowledges, a
USB low-speed transmitter and receiver, an HDLC framer and a 10BASE-T
Ethernet node (below). The core
of a CAN transmitter, for a bit stream that the host prepared (start of
frame to data field), with the CRC-15 and stuffing done by the coder:

```rust
set(pins, 1);      // recessive
shift_out(x, 32);  // number of bits, minus one
crc = null;
for _ in 0..=x {
    shift_out(pins, 1);
}
osr = crc;
x = 14;
for _ in 0..=x {
    shift_out(pins, 1);
}
set(pins, 1);      // CRC delimiter
```

## Example: 10BASE-T

`programs::ethernet` is a 10BASE-T node (IEEE 802.3 clause 14) on two
state machines at full speed (`CLKDIV` 0, 60 MHz: 6 steps per bit):

| Program | Pins | Role |
| --- | --- | --- |
| `tx()` | OUT and SET: TD+, TD- (two GPIO outputs) | Preamble and start frame delimiter, the frame, the CRC-32 frame check sequence, end of transmission, 9.6 us gap; a 100 ns link pulse every 16 ms while idle |
| `rx(sm, frame_irq)` | IN: a comparator on RD+/RD- that reads 0 when idle | Finds the start frame delimiter, returns the frame and its frame check sequence, raises `frame_irq` |

The pairs go through the usual isolation transformers. The host streams
frames through the FIFOs in quad mode, in bursts of 4 words (a word lasts
3.2 us on the line):

- Transmit: the number of frame bits minus one, then the frame from the
  destination address to the end of the payload (at least 60 bytes),
  bytes in order, each word little-endian. The program adds the rest.
- Receive: the frame and its frame check sequence in the same order, 32
  bits per word, then a last word with the remaining bits at its top, then
  a word `n`: the frame is the first `n / 8` bytes. The count word is the
  word `n` at index `(n + 1) / 32 + 1` of the frame, which lets the host
  find it without reading `FSTAT` between words. The host checks the frame
  check sequence (the CRC-32 over the frame and FCS is `0xC704DD7B`).

The receiver ends a frame on the first bit without a mid-bit transition
(the end of transmission): its line coder raises IRQ flag `4 + sm`, which
the receiver polls with `jmp pin` (`jmp_irq`) after every bit. That bit is
the one bit after the frame check sequence in the last word.
