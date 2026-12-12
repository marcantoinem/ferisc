# ferisc architecture (v2)

ferisc is a programmable protocol engine. Four small state machines (SM0 to
SM3) run programs from writable instruction memories, 256 words each. Each state
machine reads and writes pins with cycle-exact timing, shifts data through
32-bit shift registers, and exchanges words with the host through its own
transmit and receive FIFOs. Protocols such as UART, SPI and I2C are
programs, not fixed logic, so new protocols can be loaded after fabrication.

```
            host SPI (ui[0..2], uo[7])
                     │
              ┌──────┴───────┐
              │ host bridge  │ register file, IRQ flags
              └─┬──────┬───┬─┘
       program  │  TX/RX FIFOs (32 bit, 8 deep on SM0/1, 4 on SM2/3)
                │      │
                │  ┌──┴──┐ ┌─────┐ ┌─────┐ ┌─────┐
   instruction  └──│ SM0 │ │ SM1 │ │ SM2 │ │ SM3 │
   memories        ├─────┤ ├─────┤ ├─────┤ ├─────┤
   (SRAM 256x16    │imem0│ │imem1│ │imem2│ │imem3│
   per SM)         └──┬──┘ └──┬──┘ └──┬──┘ └──┬──┘
                      └───────┴───┬───┴───────┘
                         pin merge (SM3 wins)
                                   │
                    uio[7:0], uo[6:0], ui[7:3]
```

## Pins

### Tiny Tapeout pinout

| Pad | Use |
| --- | --- |
| `ui[0]` | Host SPI SCK |
| `ui[1]` | Host SPI CS (active low) |
| `ui[2]` | Host SPI MOSI |
| `ui[7:3]` | General inputs, GPIO input 8 to 12 |
| `uo[6:0]` | General outputs, GPIO output 8 to 14 |
| `uo[7]` | Host SPI MISO |
| `uio[7:0]` | Bidirectional, GPIO 0 to 7 |

In host quad mode (`HOST_CFG[0]`), `ui[5:3]` carry host data lanes 3 to 1
in and `uo[6:4]` carry them out instead of GPIO output 12 to 14. The state
machines still see `ui[5:3]` as GPIO inputs 8 to 10, so programs must not
use them while quad mode is on.

### GPIO numbering

State machines see a 16-bit GPIO space. Input and output vectors are
separate, because the Tiny Tapeout pads are split into inputs, outputs and
bidirectional pins.

| GPIO | Output drives | Input reads |
| --- | --- | --- |
| 0 to 7 | `uio_out[n]`, enabled by `uio_oe[n]` | `uio_in[n]` (the pad, so it also reads back a driven value) |
| 8 to 12 | `uo_out[n-8]` | `ui_in[n-5]` |
| 13, 14 | `uo_out[n-8]` | 0 |
| 15 | nothing | 0 |

Pin directions (`PINDIRS`) only matter for GPIO 0 to 7. Open-drain signals
such as I2C SDA and SCL are written by driving 0 and switching direction:
`set pins, 0` once, then `set pindirs, 1` to pull low and `set pindirs, 0`
to release.

All GPIO outputs and directions are reset to 0 (inputs).

### Pin groups

Each state machine has four pin groups, set in `PINCTRL`. Every group wraps
around modulo 16.

| Group | Base | Count | Used by |
| --- | --- | --- | --- |
| OUT | `out_base` | `out_count` (0 to 16) | `out pins`, `out pindirs`, `mov pins` |
| SET | `set_base` | `set_count` (0 to 5) | `set pins`, `set pindirs` |
| SIDE | `side_base` | `side_count` (0 to 5) | side-set field of every instruction |
| IN | `in_base` | always 16 | `in pins`, `mov x, pins`, `wait pin` |

When several state machines write the same GPIO in one cycle, the highest
numbered state machine wins. Within one state machine, side-set wins over
the instruction's own pin write.

## Timing

Each state machine has a clock divider `CLKDIV`: 16 bits of whole cycles in
`[15:0]` and 8 bits of fraction in `[23:16]`. It executes one step every
`CLKDIV[15:0] + 1 + CLKDIV[23:16] / 256` system clock cycles on average, so
`CLKDIV = 0` runs at full speed. The fraction adds up at every step, and
each time the sum passes a whole cycle the next step comes one cycle later:
steps are `[15:0] + 1` or `[15:0] + 2` cycles apart, and any 256 steps take
exactly `256 * ([15:0] + 1) + [23:16]` cycles. With a fraction of 0 every
step is `[15:0] + 1` cycles apart. This gives rates that are not a whole
fraction of 60 MHz, such as the 6.144 MHz bit clock of 48 kHz audio
(`CLKDIV = 0x00C40008`, 9.765625 cycles). `ferisc::config::clock_divider`
computes the value for a rate. A step either issues an instruction or burns
one delay cycle.

An instruction normally takes one step. It takes more steps when it stalls
(`wait`, blocking `push`/`pull`, autopull or autopush on a full or empty
FIFO) and when it has a delay. During a stall the side-set value is still
driven. During delay cycles nothing changes.

Pin writes become visible on the pads one system clock after the step that
issued them. The general inputs pass through a two-flop synchronizer before
any state machine or the host reads them, so a step sees the value a pad had
two system clocks earlier. A program that drives a pin and samples the reply
(an SPI master, for example) must leave that round trip between the output
step and the `in`.

## State machine registers

| Register | Width | Reset | Role |
| --- | --- | --- | --- |
| `PC` | 8 | 0 | Address of the next instruction |
| `X`, `Y` | 32 | 0 | Scratch registers and loop counters |
| `OSR` | 32 | 0 | Output shift register, filled from the TX FIFO |
| `osr_count` | 6 | 32 | Bits shifted out of `OSR` since the last fill (32 = empty) |
| `ISR` | 32 | 0 | Input shift register, emptied into the RX FIFO |
| `isr_count` | 6 | 0 | Bits shifted into `ISR` since the last push |
| `delay` | 5 | 0 | Remaining delay steps |
| `crc` | 32 | 0 | Line coder: CRC register, as wide as the polynomial of `CRCPOLY`, at the top |
| `run`, `level`, `pace` | 3, 1, 5 | 0 | Line coder: stuffing run, last line level, steps left in the bit period |
| `half`, `last` | 1, 1 | 0 | Line coder: a Manchester bit is half done; level of the RX pin at the previous step |

Program flow wraps without a jump: after executing the instruction at
`wrap_top`, the next PC is `wrap_bottom` (unless the instruction jumped).

Each state machine has its own program memory of 256 words, an IHP SRAM
macro on silicon. It reads one instruction per cycle: during a cycle the
state machine computes the address of its next instruction and the memory
returns it at the clock edge, so timing is exact whatever the other state
machines do. The memory is divided in 8 pages of 32 words: `jmp` reaches
the page of the instruction (its 5-bit address is the offset in that page),
`out pc` and `mov pc` reach any address, and the PC simply counts across a
page boundary. A program of 32 words or less at address 0 behaves exactly
as on the earlier shared 32-word memory.

## Instruction encoding

Instructions are 16 bits:

```
 15  13 12        8 7               0
┌──────┬───────────┬─────────────────┐
│opcode│ side/delay│    arguments    │
└──────┴───────────┴─────────────────┘
```

The 5-bit side/delay field is split by `side_count` (s): the top `s` bits
are the side-set value written to the SIDE pins, the remaining `5 - s` bits
are the number of delay steps after the instruction completes.

| Opcode | Mnemonic | Arguments |
| --- | --- | --- |
| 0 | `jmp` | `[7:5]` condition, `[4:0]` address |
| 1 | `wait` | `[7]` polarity, `[6:5]` source, `[4:0]` index |
| 2 | `in` | `[7:5]` source, `[4:0]` bit count (0 means 32) |
| 3 | `out` | `[7:5]` destination, `[4:0]` bit count (0 means 32) |
| 4 | `push` / `pull` | `[7]` 0 = push, 1 = pull; `[6]` if-full / if-empty; `[5]` block |
| 5 | `mov` | `[7:5]` destination, `[4:3]` operation, `[2:0]` source |
| 6 | `irq` | `[6]` clear, `[2:0]` flag index |
| 7 | `set` | `[7:5]` destination, `[4:0]` value |

### `jmp cond, addr`

| Code | Condition | Jumps when |
| --- | --- | --- |
| 0 | (none) | always |
| 1 | `!x` | `X == 0` |
| 2 | `x--` | `X != 0`, and then `X` is decremented; a 0 stays 0 |
| 3 | `!y` | `Y == 0` |
| 4 | `y--` | `Y != 0`, and then `Y` is decremented; a 0 stays 0 |
| 5 | `x!=y` | `X != Y` |
| 6 | `pin` | input GPIO `jmp_pin` is 1; with `jmp_irq`, IRQ flag `jmp_pin[2:0]` is set, and the jump clears it |
| 7 | `!osre` | `osr_count < pull_threshold` |

With `jmp_irq` (`EXECCTRL[20]`), `jmp pin` polls an event instead of a
pin: an IRQ flag set by another state machine, by the host through
`IRQ_FORCE`, or by the state machine's own line coder (flag `4 + n`). The
program decides where it checks, so its timing stays exact, and a taken
jump consumes the event like `wait 1 irq`.

### `wait polarity, source, index`

Stalls until the condition holds.

| Code | Source | Condition |
| --- | --- | --- |
| 0 | `gpio` | input GPIO `index` (absolute) equals polarity |
| 1 | `pin` | input GPIO `(in_base + index) mod 16` equals polarity |
| 2 | `irq` | IRQ flag `index` equals polarity; `wait 1 irq` clears the flag when it completes |
| 3 | reserved | never holds |

With `wait_timeout` (`EXECCTRL[21]`), X bounds every `wait`. Each step the
condition does not hold, X counts down by one; once X is 0 the wait
completes without the condition. A wait that completes on its condition
leaves X above 0, so `jmp !x` right after it catches the timeout: X = n
gives up after n steps of waiting (on step n + 1), and X = 0 ends the
`wait` at once. On the step it gives up the condition is ignored, and
`wait 1 irq` leaves the flag set for the next wait: no event is lost, and
X = 0 after a wait always means a timeout. Without the bit, X is
untouched and a `wait` can stall forever. The count shares the `jmp x--`
decrementer, and the stall tests X from the register, not the instruction.

### `in source, count`

Shifts `count` bits of the source into `ISR` and adds `count` to
`isr_count` (saturating at 32). With right shift (`in_shiftdir = 1`) the new
bits enter at the top: `ISR = (ISR >> count) | (data << (32 - count))`.
With left shift: `ISR = (ISR << count) | data`.

Sources: 0 `pins` (input vector rotated by `in_base`, zero-extended), 1 `x`,
2 `y`, 3 `null` (zeros), 6 `isr`, 7 `osr`. Codes 4 and 5 read zeros.

With autopush enabled, when `isr_count` reaches `push_threshold` after the
shift, `ISR` is pushed to the RX FIFO and cleared. If the RX FIFO is full,
the `in` instruction stalls before shifting.

### `out destination, count`

Shifts `count` bits out of `OSR` and adds `count` to `osr_count`
(saturating at 32). With right shift (`out_shiftdir = 1`) the data is the
low `count` bits and `OSR >>= count`; with left shift the data is the top
`count` bits and `OSR <<= count`.

Destinations: 0 `pins` (OUT group), 1 `x`, 2 `y`, 3 `null`, 4 `pindirs`
(OUT group), 5 `pc` (jump to the low 5 bits), 6 `isr` (also sets
`isr_count = count`). Code 7 is reserved and discards the data.

With autopull enabled, when `osr_count >= pull_threshold` before the shift,
the state machine first refills `OSR` from the TX FIFO and shifts from the
new value in the same step. If the TX FIFO is empty, `out` stalls.

### `push` and `pull`

`push` moves `ISR` into the RX FIFO, then clears `ISR` and `isr_count`.
With if-full set, it does nothing unless `isr_count >= push_threshold`.
With block set, it stalls while the RX FIFO is full; without block, the
word is dropped when the FIFO is full and `ISR` is still cleared.

`pull` loads `OSR` from the TX FIFO and clears `osr_count`. With if-empty
set, it does nothing unless `osr_count >= pull_threshold`. With block set,
it stalls while the TX FIFO is empty; without block, an empty FIFO loads
`X` into `OSR` instead.

### `mov destination, operation source`

Sources: 0 `pins`, 1 `x`, 2 `y`, 3 `null`, 4 `crc` (see the line coder),
5 `status` (all ones when the TX FIFO is empty, else zeros), 6 `isr`,
7 `osr`.

Operations: 0 none, 1 `~` (invert), 2 `::` (bit reverse), 3 reserved (none).

Destinations: 0 `pins` (OUT group), 1 `x`, 2 `y`, 3 `crc` (see the line
coder), 5 `pc`, 6 `isr` (and `isr_count = 0`), 7 `osr` (and
`osr_count = 0`). Code 4 discards.

### `irq index` and `irq clear index`

Sets or clears one of eight IRQ flags shared by all state machines and the
host. The host sees all eight flags in the `IRQ` register.

### `set destination, value`

Destinations: 0 `pins` (SET group), 1 `x`, 2 `y`, 4 `pindirs` (SET group).
`X` and `Y` are zero-extended. Other codes do nothing.

## Line coder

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

### Resync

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

### Manchester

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

### CRC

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
frontend of [frontend.md](frontend.md)) holds complete programs (see "Protocol programs" below). Those that use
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

### 10BASE-T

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

## Protocol programs

None of these protocols has dedicated logic: each is a program of
`ferisc::programs`, with a whole-chip test in `tests/` that drives the pads
against a model of the other side (a device, a bus decoder or a second
program on the same chip). Sizes are in instruction words, out of 256 per
state machine; a program must fit in one 32-word page, since `jmp` stays
in its page.

| Protocol | Programs | SMs | Words | Pins | Test against |
| --- | --- | --- | --- | --- | --- |
| UART 8N1 | `uart::tx`, `uart::rx` | 1 each | 6, 9 | TX, RX | UART decoder, generated line |
| SPI mode 0 | `spi::master` | 1 | 2 | MOSI, SCK (side-set), MISO | MOSI looped back to MISO |
| SPI mode 0 target (slave) | `spi::target`, `spi::select` | 1, or 2 to release MISO | 12, 4 | MOSI, SCK, CS inputs; MISO (GPIO 0 to 7 with `select`) | master model, another target on the bus, up to SCK = clk / 12 |
| I2C controller | `i2c::controller` | 1 | 29 | SDA, SCL open drain (GPIO 0 to 7) | bus decoder, clock stretching |
| I2C target | `i2c::monitor`, `i2c::target` | 2 | 9, 54 | SDA, SCL open drain | the controller on the same bus |
| 1-Wire controller | `onewire::controller` | 1 | 26 | one open-drain pin | DS18B20-like device: READ ROM, CRC-8 |
| WS2812 LEDs | `ws2812::tx` | 1 | 4 | side-set | pulse widths |
| PS/2 device to host | `ps2::rx` | 1 | 24 | DATA, CLK inputs | keyboard frames, parity error, frames cut short by the device or the host |
| NEC infrared | `nec::rx` | 1 | 31 | IR receiver output | frames, repeat codes, glitch, distorted pulses, a frame cut short |
| DMX512 | `dmx512::tx` | 1 | 14 | to an RS-485 driver | break, mark after break, 8N2 slots |
| I2S | `i2s::tx` | 1 | 8 | data, BCLK and LRCLK (side-set) | I2S receiver model |
| JTAG | `jtag::probe` | 1 | 6 | TDI, TMS, TCK (side-set), TDO | TAP controller: IDCODE, IR, user register |
| SWD | `swd::probe` | 1 | 15 | SWDIO (GPIO 0 to 7), SWCLK (side-set) | SW-DP: line reset, IDCODE, CTRL/STAT |
| Quadrature encoder | `quadrature::counter` | 1 | 66 (page 0 sets up, table at 32) | A, B inputs | steps both ways across 0, restart |
| CAN | `can::tx`, `can::rx` | 2 | 13, 20 | TX, RX | the two on one bus, corrupted frame |
| USB low speed | `usb::rx`, `usb::half_duplex` | 2 | 18, 24 | D-, D+ (GPIO 0 to 7 to share the pair) | TX looped back to RX; host model: control transfer; next to Ethernet |
| MIL-STD-1553B | `mil1553::tx`, `mil1553::rx` | 1 each (2 per bus) | 27, 29 | TX-/TX+ to a bus driver; receiver's positive and negative outputs | 1553 encoding; generated bus (1 % slow, parity error); buses A and B at once |
| HDLC | `hdlc::tx` | 1 | 16 | TX | flags, stuffing, CRC-16 |
| 10BASE-T | `ethernet::tx`, `ethernet::rx` | 2 | 32, 19 | TD+/TD-, comparator | 802.3 encoding |
| 10BASE-T bridge, 2 ports | `ethernet::tx`, `ethernet::rx` twice | 4 | 32, 19 | two pairs, two comparators | the host forwards frames both ways (`tests/ethernet.rs`) |
| UART, any frame (7E1, 8E1, 8N2, 9-bit, ...) | `uart::tx_frame`, `uart::rx_frame` | 1 each | 7, 9 | TX, RX; parity computed by the host (`with_parity`, `check_parity`) | 8E2 looped back, UART decoder (`tests/more_protocols.rs`) |
| I2S receiver (clock master) | `i2s::rx` | 1 | 11 | data in, BCLK and LRCLK (side-set) | I2S ADC model |
| PDM microphone, PDM output | `pdm::mic`, `pdm::out` | 1 each | 2, 1 | clock (side-set) and data in; data out | microphone model; bit stream |
| PWM, RC servo | `pwm::out` | 1 | 11 | SET pin | high and low times at 5 levels, 0 %, change on the fly |
| Clock, pulse bursts (stepper STEP) | `clock::square`, `clock::burst` | 1 each | 2, 6 | side-set | periods, pulse counts, one word per burst |
| Pulse width, HC-SR04 ranger | `pulse::high_width`, `pulse::ranger` | 1 each | 8, 10 | input (and `jmp_pin`); trigger on SET | widths from 7 to 1,001 clocks; sensor model |
| Wiegand | `wiegand::tx`, `wiegand::rx` | 1 each | 9, 11 | D0, D1 | 26-bit H10301 frames looped back, pulses on the wire |
| 74HC595, 74HC165 chains | `shift_register::out`, `shift_register::input` | 1 each | 5, 6 | data, clock and latch or load (side-set) | models of both chips |
| DHT11 / DHT22 | `dht::read` | 1 | 23 | one open-drain pin (GPIO 0 to 7) | DHT22 model: start pulse, response, 40 bits, checksum |
| DCC (model railway) | `dcc::tx` | 1 | 9 | two opposite outputs to an H-bridge | half-bit widths of a speed and an idle packet |
| SENT (SAE J2716) | `sent::tx` | 1 | 10 | output | synchronisation pulse and nibble periods |
| SPI modes 0 to 3 | `spi::master_mode` | 1 | 6 | MOSI, SCK (side-set), MISO | device model in each mode, both directions |
| Infrared remote TX (NEC, RC5, SIRC) | `ir::tx` | 1 | 5 | IR LED (carrier on OUT) | bursts and spaces of each frame; demodulator model into `pulse::levels` |
| Pulse timing (IR receivers, logic analyser) | `pulse::levels` | 1 | 11 | input (and `jmp_pin`) | every run of an IR envelope |
| LIN | `lin::tx` (+ `uart::rx`) | 1 (+ 1) | 6 | TXD (RXD) of a LIN transceiver | break (as a framing error), sync, PID, enhanced checksum, looped back |
| DALI | `dali::tx`, `dali::rx` | 1 each | 13, 6 | bus interface out and in | 16-bit forward and 8-bit backward frames on the wire and looped back |
| MDIO (clause 22, 45) | `mdio::controller` | 1 | 11 | MDIO open drain (GPIO 0 to 7), MDC (side-set) | PHY model: identifier, write then read back, absent PHY |
| HD44780 LCD (4-bit) | `hd44780::write` | 1 | 6 | D4 to D7, RS, E (side-set) | controller model: init into 4-bit mode, commands, text, waits |
| TDM (DSP mode) | `tdm::tx` | 1 | 10 | data, BCLK and FSYNC (side-set) | receiver model: 4 slots of 16 bits |
| DShot (drone ESCs) | `dshot::tx` | 1 | 4 | side-set | bit widths and periods, checksums |
| S/PDIF, AES3 out | `spdif::tx` (host biphase-mark coder `spdif::encode`) | 1 | 1 | output | decoder: preambles B/M/W, samples, parity, channel status |
| SSI absolute encoders | `ssi::read` | 1 | 7 | CLK (side-set), DATA in | 13-bit Gray code encoder model with monoflop |
| TM1637 LED display | `i2c::controller` (bytes reversed by `tm1637::*`) | 1 | 29 | DIO, CLK open drain (GPIO 0 to 7) | driver model: commands, ACKs |
| RS-485 with driver enable (Modbus RTU) | `rs485::tx` | 1 | 12 | DI, DE (side-set) | frames back to back and alone, DE timing |
| S.BUS (RC receivers) | `sbus::tx`, `sbus::rx` | 1 each | 6, 10 | inverted line | 25-byte frame looped back, 16 channels |
| PS/2 host to device | `ps2::host_tx` | 1 | 13 | DATA, CLK open drain (GPIO 0 to 7) | keyboard model: request to send, bits, parity, ACK |
| APA102 / SK9822 LEDs, MAX7219 | `spi::master`, `shift_register::out` (helpers `apa102`, `max7219`) | 1 each | 2, 5 | data and clock (and LOAD) | frames and registers decoded |
| Manchester stream (RFID, radio modules) | `manchester::tx`, `manchester::rx` | 1 each | 3, 5 | output; input (and `jmp_pin`) | payload looped back with the sender 3 % slow (clock recovery) |
| MIDI | `uart::tx`, `uart::rx` (helpers `midi`) | 1 each | 6, 9 | TX, RX | channel messages looped back, running status |
| SMPTE linear timecode (LTC) | `spdif::tx` (host coder `ltc::encode`) | 1 | 1 | output | biphase-mark decoder: timecodes, sync word, polarity bit |
| Quad SPI flash read (0x6B) | `qspi::read` | 1 | 16 | IO0 to IO3 (GPIO 0 to 7), SCK and CS (side-set) | flash model: command, address, dummy clocks, nibbles |
| SMBus with PEC | `i2c::controller` (helpers `smbus`) | 1 | 29 | SDA, SCL open drain | device model: Write Word, Read Word with PEC, absent device |
| HDMI CEC initiator | `cec::initiator` | 1 | 13 | CEC line open drain (GPIO 0 to 7) | TV model: start bit, blocks, ACK, unacknowledged poll |
| DMX512 receiver | `dmx512::rx` | 1 | 10 | from an RS-485 receiver | two packets from `dmx512::tx`: break marker, start code, slots (`tests/more_protocols_2.rs`) |
| Modbus RTU | `rs485::tx`, `uart::rx_frame` (helpers `modbus`) | 1 each | 12, 9 | DI, DE; RO | 8E1 request and response looped back, CRC-16 |
| IRIG-B time code | `spdif::tx` (host coder `irig::encode`) | 1 | 1 | output | pulse widths decoded into times |
| BiSS-C encoders | `biss::read` | 1 | 15 | MA (side-set), SLO in | encoder model: ack, start, CDS, 18-bit position, error and warning, CRC-6 |
| SDI-12 | `sdi12::tx`, `sdi12::rx` | 1 each | 10, 10 | data line (GPIO 0 to 7) | sensor model: break, "0M!", answer after the line is released |
| Pattern generator, logic analyser | `parallel::out`, `parallel::capture` | 1 each | 1, 2 | up to 32 OUT / IN pins | stepper half steps looped back, trigger on a pin |
| 8080 display bus | `parallel::i8080` | 1 | 4 | D0 to D7, D/C, /WR (side-set) | transfers latched on /WR |
| Sigma-delta ADC, touch key, key matrix | `sensing::sigma_delta`, `sensing::touch`, `sensing::keypad` | 1 each | 3, 10, 12 | comparator and RC; electrode; rows (GPIO 0 to 7) and columns | RC models: density, discharge time with and without a finger; 4x4 matrix |
| USB Power Delivery | `spdif::tx` (host coder `usb_pd::encode`), `bmc::rx` | 1 each | 1, 18 | CC line (through a PHY or level shifter) | Source_Capabilities, GoodCRC, SOP' Request, Hard Reset looped back; 4b5b, CRC-32, the line decoded on its own (`tests/more_protocols_3.rs`) |
| HX711 load cell ADC | `hx711::read` | 1 | 8 to 12 | PD_SCK (side-set), DOUT | ADC model: ready, 24 bits, 25 and 27 pulses |
| RC PPM, pulse trains | `ppm::tx` | 1 | 6 | output | pulse widths and positions of two frames |
| Frequency counter | `pulse::period` | 1 | 10 | input | the PPM line: every period to the step |
| SK6812 RGBW LEDs | `ws2812::tx_rgbw` | 1 | 4 | data (side-set) | pulse widths decoded into 32-bit colours |
| CRSF (ExpressLRS) | `uart::tx`, `uart::rx` (helpers `crsf`) | 1 each | 6, 9 | TX, RX | RC channels frame at exactly 420,000 baud (fractional divider), CRC-8 |
| Quadrature encoder simulator | `parallel::out` (helper `quadrature::pattern`) | 1 | 1 | A, B | `quadrature::counter` on another SM: positions after each move |
| Microwire EEPROM (93C46) | `spi::master_mode` (helpers `microwire`) | 1 | 6 | DI, SK (side-set), DO | 93C46 model: start bit, READ, dummy 0, 16 bits |
| MAX31855 thermocouple | `spi::master_mode` (helper `max31855::decode`) | 1 | 6 | SCK (side-set), SO | chip model: the datasheet's temperatures, open thermocouple fault |

### Independent decoders

The tests above check each program against models written for ferisc. In
`tests/sigrok.rs` the pads are recorded instead and decoded by sigrok's
protocol decoders (libsigrokdecode, through `sigrok-cli` in `nix develop
.#sim`), which share no code or assumptions with ferisc: a capture's
sample rate is chosen so that the test's step rate becomes the protocol's
real rate, so the decoders also check the timing. The tests compare the
decoders' annotations (bytes, fields, ACKs, CRC verdicts and warnings)
with what was sent. Covered (26 protocols, 22 tests): UART, SPI in all
four modes, I2C (controller and target on one bus), CAN (stuffing, CRC-15,
ACK), 1-Wire (reset, presence, READ ROM and its CRC), USB low speed (NRZI,
stuff bits, CRC5 and CRC16), JTAG (TAP states, IR and DR scans), MDIO,
I2S, TDM (DSP mode A: the host starts the data one bit late), WS2812 and
SK6812, DMX512, MIDI, Modbus RTU (request and response CRCs), S.BUS,
S/PDIF, USB Power Delivery (4b5b, CRC-32, Hard Reset), HDMI CEC (with a
TV's ACKs), DALI, Wiegand, NEC, RC5 and SIRC remotes (through a receiver
model), and LIN. The captures stay in `target/tmp/sigrok/` to look at in
PulseView.

### Timing contracts

`ferisc::timing::intervals` reads a compiled program and walks every path
through its code, without running it, from each event of its timing to the
next one: an output or pin direction write, a side-set change, an input
sample. A `wait` is where the outside world sets the time, so measures
start at its completion and never cross it; FIFOs are taken not to stall,
and both ways of every branch are followed. The result is the set of step
counts between events, plus whether a loop without events (a delay counted
by X or Y) or a jump through `pc` makes timing depend on data.
`tests/timing_contracts.rs` holds a contract for each of the protocol
programs: for those whose timing follows from their parameters (UART, LIN,
SDI-12 and RS-485 bit times and sample points, Manchester, BMC and DALI
half bits, I2C quarters, WS2812 phases, SPI and clock phases...) the
contract is that formula, checked at two parameter sets, and for the
others the exact set as it is. A branch one step longer than its twin or a
forgotten delay adds an interval, and the test fails (it checks this on
two broken programs).

Some patterns recur, and show how far the instruction set goes without new
hardware:

- Open drain (I2C, 1-Wire, SWD): the output value stays 0 and `set pindirs`
  or `out pindirs` pulls the line low; a 1 bit releases it, so data is
  inverted with `mov osr, ~osr` before `out pindirs`.
- One word per transfer that carries its own framing bits (the I2C
  controller's START and STOP flags, the 1-Wire reset flag, the SWD read
  or write command), so the host never has to wait for the line.
- Several state machines on one bus that signal each other through IRQ
  flags: the I2C target's monitor raises START, which the target waits
  for at idle and tests between bits with `jmp pin` and `jmp_irq`; the USB
  receiver polls the end of packet flag of `usb::half_duplex` the same way.
- Half duplex on one state machine: `usb::half_duplex` watches the line
  for the end of packet while its TX FIFO is empty (`mov x, ~status`), and
  when the host queues a packet it takes the pair with `set pindirs`,
  sends it and lets go. With `usb::rx` it is a whole low-speed device on
  two state machines, so a chip runs it next to 10BASE-T (tested in
  `tests/ethernet.rs`): every state machine has its own line coder.
- MIL-STD-1553: the sync, 1.5 bits positive then 1.5 negative, breaks the
  Manchester code on purpose, so it goes out as raw `set pins` levels; the
  receiver finds it as a level held longer than any data bit can hold it.
  The odd parity bit is a 1-bit CRC (polynomial x + 1, `crc_poly` 0x8000),
  computed by the line coder on both sides. Buses A and B run at once.
- Two Ethernet ports: two receivers follow two partners' clocks at once,
  so the chip is a 2-port bridge, the host storing and forwarding frames.
  A receiver and a transmitter at full rate together need 20 Mbit/s plus
  the SPI commands, the dummy cycles and the status polls. With SCK at the
  speed of the system clock (240 Mbit/s raw in quad mode) the bridge keeps
  up with both lines at full rate, frames one 802.3 gap apart; with SCK at
  clk / 8 (30 Mbit/s) it holds at about 60 % of the line's capacity
  (`two_port_bridge` in `tests/ethernet.rs`).
- Computed jumps: the quadrature counter jumps through a 16-entry table
  with `mov pc, isr`, indexed by the previous and the new pin state. The
  frontend's `place(32)` puts the table at address 32, after set-up code
  on page 0 that the state machine runs into at every start.
- Timeouts as loops: long delays are `jmp x--` loops of `nop [31]` (the
  1-Wire reset pulse is 500 us at 1 MHz).
- Bounded waits: the PS/2 and NEC receivers run with `wait_timeout`. X is
  set to 31 before a `wait` for the next clock edge or burst, and `jmp !x`
  after it drops a frame that stopped half way, so the next frame is not
  read out of step. A wait that has no limit (the line idle between
  frames) is the same `wait` in a loop that repeats while X ends at 0.

## Host interface

The host (the RP2350 on the Tiny Tapeout demo board) talks to ferisc over
SPI mode 0, most significant bit first. The port is clocked by SCK itself
(`src/ferisc_spi.sv`): its shift register and its edge counter are flops on
SCK, and three event signals cross to the system clock, each through two
flops. SCK is a clock of its own, unrelated to the system clock, and may be
as fast as the system clock: 60 MHz.

Quad mode: after `HOST_CFG[0]` is set, the following transactions move 4
bits per SCK edge, the command byte included, most significant nibble
first: lane 0 is MOSI / MISO, lanes 3 to 1 are `ui[5:3]` in and `uo[6:4]`
out. At 60 MHz that is 240 Mbit/s, a word every 8 clocks. The mode changes
within 4 system clocks of the last SCK edge of the write to `HOST_CFG`,
which must be the last word of its transaction; writing 0 to `HOST_CFG` (in
quad mode) goes back to single lane.

A transaction is one command byte followed by 32-bit words; a read has
dummy SCK cycles in between, during which the port fetches the first word:

```
write  CS ‾\_ [W A6..A0] [word] [word] ... _/‾
read   CS ‾\_ [0 A6..A0] [dummy] [word] [word] ... _/‾

SCK cycles      command   dummy   word
single lane        8        8      32
quad               2        6       8
```

Bit 7 of the command is 1 for a write. The address increments after each
word, except for FIFO addresses, so the whole program can be written in one
transaction.

Timing:

- MOSI and the lanes are sampled on the rising edge of SCK: at the pins of
  the design they are stable from 4 ns before it to 2 ns after it. A mode 0
  host changes them on the falling edge.
- MISO and its lanes change after a rising edge of SCK and keep their value
  until the next one: the host samples them at the next rising edge, as it
  would in mode 0 with a slow device, or later by the delay of the pads and
  the board when SCK is fast. They are 0 during the command and the dummy
  cycles.
- SCK is at most as fast as the system clock, and idles low.
- CS high resets the port, without a clock. Between two transactions it
  stays high for at least 4 periods of the system clock.
- A write takes effect within 4 system clocks of the last SCK edge of its
  word.

Reads are prepared ahead. The port captures the register at the command's
address within 4 system clocks of the last edge of the command, and sends
it after the dummy cycles. A word counts as read when the host samples its
first bit, on the rising edge after the one that launched it: an RX FIFO
then pops, the address increments, and the port captures the next word,
which follows the current one without a gap. A word that was captured but
never clocked is not read, so a transaction that ends after a whole number
of words loses nothing; a word clocked in part is read. A register is thus
captured up to 7 SCK cycles before its first bit goes out, 31 in single
lane mode.

If an RX FIFO is empty at the capture, the read returns 0 and pops nothing:
a word pushed meanwhile waits for the next read. When the host clocks that
0 out, the underflow flag of `FDEBUG` is set, which tells it apart from
data.

Restarting a state machine clears its PC, X, Y, ISR, OSR, counters, delay
and line coder state, and empties both of its FIFOs. Configuration is kept.

### FIFOs

Each state machine has a TX and an RX FIFO in latches, which it pulls from
and pushes to in one cycle. They are 8 words deep. For fast streams
(10BASE-T), keep the FIFOs topped up with bursts, in quad mode when SCK is
slow: 8 words are 25.6 us at 10 Mbit/s. `FDEBUG` then tells the host
whether a burst came too early (an RX read found the FIFO empty) or too
late (a state machine waited, or a TX write was dropped).

FIFO link: with `SHIFTCTRL[4]` (`tx_link`) of a state machine, its TX FIFO
takes its words from the RX FIFO of the state machine that `SHIFTCTRL[6:5]`
names, while there is a word and room for it. The words travel on the write
bus of the host: each RX FIFO has the bus one clock cycle in four, so a
link carries up to one word every four cycles (15 million words per second
at 60 MHz), and a host write delays it by a cycle.
What one state machine pushes, the other pulls, in order and with the
usual back-pressure (a full TX FIFO leaves the words in the RX FIFO, which
then stalls the pusher), without the host: a protocol bridge runs on the
chip alone, and a stream does not depend on the host link. Every TX FIFO
chooses its source, so the links form any pattern:

- a chain, 0 to 1 to 2 to 3, or two state machines that exchange words
  both ways;
- one RX FIFO feeding several TX FIFOs: each gets every word, and a word
  moves when all of them have room;
- a state machine fed by its own RX FIFO, which gives it one queue of
  both FIFOs.

While a TX FIFO is linked, host writes to that `TXF` are ignored. While an
RX FIFO feeds a TX FIFO, host reads of that `RXF` return its oldest word
without removing it.

A forced instruction from `EXEC[n]` runs at the state machine's next step,
even when the state machine is disabled, and replaces the instruction at
`PC` for that step. It does not advance `PC` unless it jumps (`jmp`,
`out pc`, `mov pc`), so `EXEC` of `jmp n` is how the host starts a state
machine at address `n`. A forced instruction that stalls stays pending until
it completes.

## Typical host sequence

1. Write the program into `INSTR[0..]` in one burst.
2. Write `CLKDIV`, `EXECCTRL`, `SHIFTCTRL`, `PINCTRL` and, for coded protocols, `CODECTRL` and `CRCPOLY` for each state machine used. A program built with the `ferisc` crate carries everything but the pins and the clock divider: `Program::registers` gives the six values.
3. Optionally use `EXEC` to run setup instructions such as `set pindirs, 1` or `jmp start`.
4. Set the enable bits in `CTRL`.
5. Stream data through `TXF`/`RXF`, polling `FSTAT`.
