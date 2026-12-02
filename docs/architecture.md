# ferisc architecture (v2)

ferisc is a programmable protocol engine. Four small state machines (SM0 to
SM3) run programs from a shared, writable instruction memory. Each state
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
       program  │  TX/RX FIFOs (4 x 32 bit each way, per SM)
                │      │
   ┌────────────┴┐  ┌──┴──┐ ┌─────┐ ┌─────┐ ┌─────┐
   │ instruction │──│ SM0 │ │ SM1 │ │ SM2 │ │ SM3 │
   │ memory 32x16│  └──┬──┘ └──┬──┘ └──┬──┘ └──┬──┘
   └─────────────┘     └───────┴───┬───┴───────┘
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

Each state machine has a 16-bit clock divider `CLKDIV`. It executes one
step every `CLKDIV + 1` system clock cycles, so `CLKDIV = 0` runs at full
speed. A step either issues an instruction or burns one delay cycle.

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
| `PC` | 5 | 0 | Address of the next instruction |
| `X`, `Y` | 32 | 0 | Scratch registers and loop counters |
| `OSR` | 32 | 0 | Output shift register, filled from the TX FIFO |
| `osr_count` | 6 | 32 | Bits shifted out of `OSR` since the last fill (32 = empty) |
| `ISR` | 32 | 0 | Input shift register, emptied into the RX FIFO |
| `isr_count` | 6 | 0 | Bits shifted into `ISR` since the last push |
| `delay` | 5 | 0 | Remaining delay steps |

Program flow wraps without a jump: after executing the instruction at
`wrap_top`, the next PC is `wrap_bottom` (unless the instruction jumped).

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
| 2 | `x--` | `X != 0`, and `X` is decremented in every case |
| 3 | `!y` | `Y == 0` |
| 4 | `y--` | `Y != 0`, and `Y` is decremented in every case |
| 5 | `x!=y` | `X != Y` |
| 6 | `pin` | input GPIO `jmp_pin` is 1 |
| 7 | `!osre` | `osr_count < pull_threshold` |

### `wait polarity, source, index`

Stalls until the condition holds.

| Code | Source | Condition |
| --- | --- | --- |
| 0 | `gpio` | input GPIO `index` (absolute) equals polarity |
| 1 | `pin` | input GPIO `(in_base + index) mod 16` equals polarity |
| 2 | `irq` | IRQ flag `index` equals polarity; `wait 1 irq` clears the flag when it completes |
| 3 | reserved | never holds |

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

Sources: 0 `pins`, 1 `x`, 2 `y`, 3 `null`, 5 `status` (all ones when the
TX FIFO is empty, else zeros), 6 `isr`, 7 `osr`. Code 4 reads zeros.

Operations: 0 none, 1 `~` (invert), 2 `::` (bit reverse), 3 reserved (none).

Destinations: 0 `pins` (OUT group), 1 `x`, 2 `y`, 5 `pc`, 6 `isr` (and
`isr_count = 0`), 7 `osr` (and `osr_count = 0`). Codes 3 and 4 discard.

### `irq index` and `irq clear index`

Sets or clears one of eight IRQ flags shared by all state machines and the
host. The host sees all eight flags in the `IRQ` register.

### `set destination, value`

Destinations: 0 `pins` (SET group), 1 `x`, 2 `y`, 4 `pindirs` (SET group).
`X` and `Y` are zero-extended. Other codes do nothing.

## Host interface

The host (the RP2350 on the Tiny Tapeout demo board) talks to ferisc over
SPI mode 0, most significant bit first. The SPI pins pass through
two-flop synchronizers in the system clock domain, so SCK must stay at or
below an eighth of the system clock (6.25 MHz at 50 MHz). MISO changes a few
system clocks after each rising SCK edge.

A transaction is one command byte followed by 32-bit words:

```
CS ‾‾\____________________________________________/‾‾
MOSI  [W A6..A0] [D31..D24] [D23..D16] [D15..D8] [D7..D0] [next word]...
MISO  [ 0      ] [read data, MSB first ............... ] ...
```

Bit 7 of the command is 1 for a write. The address increments after each
word, except for FIFO addresses, so the whole program can be written in one
transaction. A read captures its register when the last bit of the command
or of the previous word arrives; reading an RX FIFO pops it at that moment.

### Register map

| Address | Name | Access | Content |
| --- | --- | --- | --- |
| 0x00 to 0x1F | `INSTR[n]` | RW | Instruction memory, low 16 bits |
| 0x20 | `CTRL` | RW | `[3:0]` SM enable; `[7:4]` SM restart (write 1, reads 0) |
| 0x21 | `FSTAT` | R | `[3:0]` RX full, `[11:8]` RX empty, `[19:16]` TX full, `[27:24]` TX empty |
| 0x22 | `IRQ` | RW | `[7:0]` IRQ flags; write 1 to clear |
| 0x23 | `IRQ_FORCE` | W | Write 1 to set IRQ flags |
| 0x24 | `PADOUT` | R | `[15:0]` GPIO outputs, `[31:16]` GPIO directions |
| 0x25 | `PADIN` | R | `[15:0]` GPIO inputs |
| 0x26 | `ID` | R | `0x46520002` ("FR", version 2) |
| 0x28 + n | `TXF[n]` | W | Push to the TX FIFO of SM n (dropped when full) |
| 0x2C + n | `RXF[n]` | R | Pop from the RX FIFO of SM n (0 when empty) |
| 0x30 + 4n | `CLKDIV[n]` | RW | `[15:0]` clock divider |
| 0x31 + 4n | `EXECCTRL[n]` | RW | `[4:0]` wrap_bottom, `[12:8]` wrap_top, `[19:16]` jmp_pin |
| 0x32 + 4n | `SHIFTCTRL[n]` | RW | `[0]` autopush, `[1]` autopull, `[2]` in_shiftdir, `[3]` out_shiftdir, `[12:8]` push_threshold, `[20:16]` pull_threshold (0 means 32) |
| 0x33 + 4n | `PINCTRL[n]` | RW | `[3:0]` out_base, `[8:4]` out_count, `[12:9]` set_base, `[15:13]` set_count, `[19:16]` side_base, `[22:20]` side_count, `[27:24]` in_base |
| 0x40 + n | `PC[n]` | R | Current PC of SM n |
| 0x44 + n | `EXEC[n]` | W | Execute `[15:0]` as the next instruction of SM n |

Reset values: `CTRL = 0`, `CLKDIV = 0`, `EXECCTRL` has `wrap_top = 31` and
`wrap_bottom = 0`, `SHIFTCTRL` has both shift directions right and both
thresholds 0 (32), `PINCTRL = 0`.

Restarting a state machine clears its PC, X, Y, ISR, OSR, counters and
delay, and empties both of its FIFOs. Configuration is kept.

A forced instruction from `EXEC[n]` runs at the state machine's next step,
even when the state machine is disabled, and replaces the instruction at
`PC` for that step. It does not advance `PC` unless it jumps (`jmp`,
`out pc`, `mov pc`), so `EXEC` of `jmp n` is how the host starts a state
machine at address `n`. A forced instruction that stalls stays pending until
it completes.

## Typical host sequence

1. Write the program into `INSTR[0..]` in one burst.
2. Write `CLKDIV`, `EXECCTRL`, `SHIFTCTRL` and `PINCTRL` for each state machine used.
3. Optionally use `EXEC` to run setup instructions such as `set pindirs, 1` or `jmp start`.
4. Set the enable bits in `CTRL`.
5. Stream data through `TXF`/`RXF`, polling `FSTAT`.
