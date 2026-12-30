# Host interface

The host (the RP2350 of the Tiny Tapeout demo board, or any SPI master)
controls ferisc through one SPI port: it loads programs, configures and
starts the state machines, and streams data through their FIFOs. Everything
the chip does is reachable from these registers; there is no other control
path.

- [Transactions](#transactions): command byte, dummy cycles, words; single and quad lane
- [Timing](#timing-of-the-port)
- [Register map](#register-map), then [one table per register](#register-reference)
- [Program memory](#program-memory)
- [FIFOs](#fifos), [FIFO link](#fifo-link) and [forced instructions](#forced-instructions-exec)
- [Typical host sequence](#typical-host-sequence), with a [worked example](#worked-example-a-115200-baud-uart)

`host/ferisc.py` (MicroPython, for the demo board: [demo-board.md](demo-board.md)),
[`crates/ferisc-harness`](../crates/ferisc-harness/src/host/) (Rust, used by every whole-chip test) and `test/test.py`
(Python, cocotb) are three complete host implementations to read alongside
this page.

## Transactions

The port speaks SPI mode 0, most significant bit first. It is clocked by
SCK itself (`rtl/sv/ferisc_spi.sv`): its shift register and its edge counter
are flops on SCK, and three event signals cross to the system clock, each
through two flops. SCK is a clock of its own, unrelated to the system clock, and may be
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

## Timing of the port

- MOSI and the lanes are sampled on the rising edge of SCK: at the pins of
  the design they are stable from 4 ns before it to 2 ns after it. A mode 0
  host changes them on the falling edge.
- MISO and its lanes change after a rising edge of SCK and keep their value
  until the next one: the host samples them at the next rising edge, as it
  would in mode 0 with a slow device, or later by the delay of the pads and
  the board when SCK is fast. A bit-banged host must read MISO before it
  raises SCK, not after. They are 0 during the command and the dummy
  cycles.
- SCK is at most as fast as the system clock, and idles low.
- CS high resets the port, without a clock. Between two transactions it
  stays high for at least 4 periods of the system clock.
- A write takes effect within 4 system clocks of the last SCK edge of its
  word.

### Reads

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

## Register map

Addresses are 7 bits. Every register is 32 bits wide on the wire; bits not
listed read 0 and ignore writes. Per-state-machine registers repeat for
`n` = 0 to 3.

| Address | Name | Access | Summary |
| --- | --- | --- | --- |
| `0x00`-`0x1F` | `INSTR[k]` | RW | Program memory window: word `32 * page + k` ([Program memory](#program-memory)) |
| `0x20` | `CTRL` | RW | Enable and restart state machines |
| `0x21` | `FSTAT` | R | FIFO full/empty flags |
| `0x22` | `IRQ` | RW1C | The eight IRQ flags |
| `0x23` | `IRQ_FORCE` | W | Set IRQ flags |
| `0x24` | `PADOUT` | R | GPIO outputs and directions as driven |
| `0x25` | `PADIN` | R | GPIO inputs after the synchroniser |
| `0x26` | `ID` | R | `0x4652000C` |
| `0x27` | `FDEBUG` | RW1C | Sticky FIFO underflow/overflow/stall and late flags |
| `0x28 + n` | `TXF[n]` | W | Push a word to the TX FIFO of SM n |
| `0x2C + n` | `RXF[n]` | R | Pop a word from the RX FIFO of SM n |
| `0x30 + 4n` | `CLKDIV[n]` | RW | Clock divider |
| `0x31 + 4n` | `EXECCTRL[n]` | RW | Wrap, jmp pin, `jmp_irq`, `wait_timeout` |
| `0x32 + 4n` | `SHIFTCTRL[n]` | RW | Autopush/pull, shift directions, thresholds, FIFO link |
| `0x33 + 4n` | `PINCTRL[n]` | RW | Pin groups |
| `0x40 + n` | `PC[n]` | R | Program counter |
| `0x44 + n` | `EXEC[n]` | W | Run one instruction now |
| `0x48 + n` | `CODECTRL[n]` | RW | Line coder |
| `0x4C` | `IMEM_PAGE` | RW | Program memory page and write mask |
| `0x4D` | `HOST_CFG` | RW | Quad mode |
| `0x4E` | `TIME` | R | The shared clock: system clock cycles since reset, modulo 2^32, when the read takes the word |
| `0x50 + n` | `CRCPOLY[n]` | RW | CRC polynomial of the line coder |

RW1C: write 1 to a bit to clear it. The Rust crate names every address in
`ferisc_harness::Reg` (`Reg::clkdiv(n)`, `Reg::txf(n)`, ...).

## Register reference

### `CTRL` (`0x20`)

| Bits | Name | Access | Reset | Description |
| --- | --- | --- | --- | --- |
| `[3:0]` | `enable` | RW | 0 | Bit n runs SM n |
| `[7:4]` | `restart` | W | - | Writing 1 to bit 4 + n restarts SM n (reads 0) |

Restarting a state machine clears its PC, X, Y, ISR, OSR, counters, delay
and line coder state, and empties both of its FIFOs. Configuration is kept.

### `FSTAT` (`0x21`), read only

| Bits | Description |
| --- | --- |
| `[3:0]` | RX FIFO of SM n full |
| `[11:8]` | RX FIFO of SM n empty |
| `[19:16]` | TX FIFO of SM n full |
| `[27:24]` | TX FIFO of SM n empty |

Reset value `0x0F00_0F00` (every FIFO empty).

### `IRQ` (`0x22`) and `IRQ_FORCE` (`0x23`)

`IRQ[7:0]` are the eight flags shared by the state machines (`irq`, `wait
irq`, `jmp pin` with `jmp_irq`) and the host: write 1 to clear. Writing 1 to
a bit of `IRQ_FORCE` sets that flag. Flags `4 + n` are also raised by the
line coder of SM n (stuff error, Manchester violation).

### `PADOUT` (`0x24`) and `PADIN` (`0x25`), read only

`PADOUT[15:0]` is the GPIO output vector and `[31:16]` the direction vector,
as the state machines drive them. `PADIN[15:0]` is the input vector after
the two-flop synchroniser, the value the state machines see.

### `FDEBUG` (`0x27`)

Sticky flags, write 1 to clear. They tell a streaming host whether its
bursts came too early or too late.

| Bits | Set when |
| --- | --- |
| `[3:0]` | The host clocked out a read of an empty RX FIFO of SM n (the 0 it got is not data) |
| `[7:4]` | A `wait 1 time` of SM n completed a step or more after its deadline ([isa.md](isa.md#wait-polarity-source-index)) |
| `[11:8]` | SM n stalled on a full RX FIFO, or dropped a word (`push noblock`) |
| `[19:16]` | The host wrote to a full TX FIFO of SM n (the word is lost) |
| `[27:24]` | SM n stalled on an empty TX FIFO |

### `CLKDIV[n]` (`0x30 + 4n`)

| Bits | Access | Reset | Description |
| --- | --- | --- | --- |
| `[15:0]` | RW | 0 | Whole cycles per step, minus one |
| `[23:16]` | RW | 0 | Fraction of a cycle, in 1/256 |

One step every `[15:0] + 1 + [23:16] / 256` system clocks on average; see
[architecture.md](architecture.md#timing). `ferisc::ClockDivider`
computes the value for a step rate.

### `EXECCTRL[n]` (`0x31 + 4n`)

| Bits | Name | Reset | Description |
| --- | --- | --- | --- |
| `[7:0]` | `wrap_bottom` | 0 | Address executed after `wrap_top` |
| `[15:8]` | `wrap_top` | 31 | Last address before wrapping |
| `[19:16]` | `jmp_pin` | 0 | GPIO tested by `jmp pin`, or IRQ flag `[18:16]` with `jmp_irq` |
| `[20]` | `jmp_irq` | 0 | `jmp pin` tests (and clears) an IRQ flag instead of a pin |
| `[21]` | `wait_timeout` | 0 | X bounds every `wait` ([isa.md](isa.md#wait-polarity-source-index)) |

### `SHIFTCTRL[n]` (`0x32 + 4n`)

| Bits | Name | Reset | Description |
| --- | --- | --- | --- |
| `[0]` | `autopush` | 0 | Push `ISR` when `isr_count` reaches the push threshold |
| `[1]` | `autopull` | 0 | Refill `OSR` when `osr_count` reaches the pull threshold |
| `[2]` | `in_shiftdir` | 1 | 1: `in` shifts right (new bits at the top) |
| `[3]` | `out_shiftdir` | 1 | 1: `out` shifts right (LSB first) |
| `[4]` | `tx_link` | 0 | The TX FIFO is fed by an RX FIFO ([FIFO link](#fifo-link)) |
| `[6:5]` | `tx_src` | 0 | The SM whose RX FIFO feeds it |
| `[12:8]` | `push_threshold` | 0 | Bits, 0 means 32 |
| `[20:16]` | `pull_threshold` | 0 | Bits, 0 means 32 |

### `PINCTRL[n]` (`0x33 + 4n`)

| Bits | Name | Reset | Description |
| --- | --- | --- | --- |
| `[3:0]` | `out_base` | 0 | First GPIO of the OUT group |
| `[8:4]` | `out_count` | 0 | OUT pins, 0 to 16 |
| `[12:9]` | `set_base` | 0 | First GPIO of the SET group |
| `[15:13]` | `set_count` | 0 | SET pins, 0 to 5 |
| `[19:16]` | `side_base` | 0 | First GPIO of the SIDE group |
| `[22:20]` | `side_count` | 0 | Side-set bits, 0 to 5 (taken from the delay field) |
| `[27:24]` | `in_base` | 0 | GPIO read as bit 0 by `in pins` |

Groups wrap around modulo 16 ([architecture.md](architecture.md#pin-groups)).

### `PC[n]` (`0x40 + n`), read only

The address of the next instruction of SM n.

### `EXEC[n]` (`0x44 + n`), write only

`[15:0]` is run as the next instruction of SM n; see
[Forced instructions](#forced-instructions-exec).

### `CODECTRL[n]` (`0x48 + n`)

| Bits | Name | Description |
| --- | --- | --- |
| `[0]` | `tx_code` | `out pins, 1` sends coded bits |
| `[1]` | `rx_code` | `in pins, 1` receives coded bits |
| `[2]` | `nrzi` | NRZI: a zero toggles the line |
| `[3]` | `stuff_ones` | 0: stuff after equal levels (CAN); 1: after ones (USB, HDLC) |
| `[6:4]` | `stuff_len` | Run length that calls for a stuff bit, 0 = off |
| `[7]` | `resync` | Re-centre the sample point on every input edge |
| `[12:8]` | `bit_steps` | Bit period in steps, minus one (half a bit with Manchester) |
| `[13]` | `manchester` | Manchester code |

All 0 after reset. Details in [line-coder.md](line-coder.md).

### `IMEM_PAGE` (`0x4C`)

| Bits | Reset | Description |
| --- | --- | --- |
| `[2:0]` | 0 | Page (32 words) that `INSTR` shows |
| `[3]` | 0 | Unused: stored and read back, no effect |
| `[7:4]` | `0xF` | Memories that an `INSTR` write reaches: bit 4 + n for SM n |

### `HOST_CFG` (`0x4D`)

`[0]`: quad mode. The write that sets or clears it must be the last word of
its transaction; the new mode applies from the next transaction.

### `CRCPOLY[n]` (`0x50 + n`)

The polynomial of the line coder's CRC, of any width from 1 to 32 bits,
without its leading term, top-aligned (most significant coefficient in bit
31): `0x80050000` for the CRC-16 `0x8005`. Reset `0x04C11DB7`, the CRC-32 of
IEEE 802.3. See [line-coder.md](line-coder.md#crc).

## Program memory

Each state machine has 256 words of program memory, an IHP SRAM macro. The
host sees it through the 32-word window `INSTR[0..31]`:

- `IMEM_PAGE[2:0]` picks the page: `INSTR[k]` is word `32 * page + k`;
- `IMEM_PAGE[7:4]` picks which memories a write reaches. After reset it is
  `0xF`: a write reaches all four, so one burst loads the same program
  everywhere. A read returns the memory of the lowest selected state machine
  (SM 0's when none is selected).

A host access takes the memory's port for that cycle, so load programs
while their state machines are disabled.

## FIFOs

Each state machine has a TX and an RX FIFO in latches, which it pulls from
and pushes to in one cycle. They are 8 words deep. For fast streams
(10BASE-T), keep the FIFOs topped up with bursts, in quad mode when SCK is
slow: 8 words are 25.6 us at 10 Mbit/s. `FDEBUG` then tells the host
whether a burst came too early (an RX read found the FIFO empty) or too
late (a state machine waited, or a TX write was dropped).

## FIFO link

With `SHIFTCTRL[4]` (`tx_link`) of a state machine, its TX FIFO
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

## Forced instructions (`EXEC`)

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

## Worked example: a 115,200 baud UART

This is the sequence of the datasheet's test ([info.md](info.md#how-to-test)),
byte for byte. It loads the 6-word UART transmitter of
[getting-started.md](getting-started.md) on SM0 with TX on GPIO 8 (`uo[0]`).

| Step | Command byte | Words | Meaning |
| --- | --- | --- | --- |
| 1 | `0x26` (read `ID`) | one word read | Expect `0x4652000C` |
| 2 | `0x80` (write `INSTR[0]`) | `0x80A0 0xE600 0xE027 0x6601 0x0043 0xE601` | The program, in one burst |
| 3 | `0xB0` (write `CLKDIV[0]`) | `0x001B0040 0x00000500 0x0000000C 0x00003018` | `CLKDIV`, `EXECCTRL`, `SHIFTCTRL`, `PINCTRL` of SM0 |
| 4 | `0xC4` (write `EXEC[0]`) | `0xE001` | `set pins, 1`: the idle level |
| 5 | `0xA0` (write `CTRL`) | `0x1` | Enable SM0 |
| 6 | `0xA8` (write `TXF[0]`) | one byte per word | Bytes go out at 115,200 baud, 8N1 |

Step 3 relies on the address auto-increment: `0x30` to `0x33` are the four
configuration registers of SM0. `CLKDIV = 0x001B0040` is 64 + 27/256, one
step every 65.105 clocks, so 8 steps make one bit of 1/115,200 s to within
20 ppm.
