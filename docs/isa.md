# Instruction set

Reference for the eight instructions a state machine runs. The encoding is
deliberately close to the RP2040 PIO, so PIO knowledge carries over; the
differences are listed in [architecture.md](architecture.md#compared-with-the-rp2040-pio).
Programs are normally written in Rust ([frontend.md](frontend.md)), which
produces these words; the `ferisc::asm` text assembler reads the syntax used
below.

- [Programmer's model](#state-machine-registers): the registers of a state machine
- [Encoding](#encoding): the 16-bit word, side-set and delay
- One section per instruction: [`jmp`](#jmp-cond-addr), [`wait`](#wait-polarity-source-index),
  [`in`](#in-source-count), [`out`](#out-destination-count),
  [`push` and `pull`](#push-and-pull), [`mov`](#mov-destination-operation-source),
  [`irq`](#irq-index-and-irq-clear-index), [`set`](#set-destination-value)
- [Operand codes at a glance](#operand-codes-at-a-glance)

## Execution model

A state machine executes one *step* every `CLKDIV` system clocks (see
[architecture.md](architecture.md#timing)). In a step it either issues one
instruction or burns one delay cycle. An instruction takes exactly one step,
plus its delay field, unless it stalls:

| Instruction | Stalls while |
| --- | --- |
| `wait` | its condition does not hold (bounded by X with `wait_timeout`) |
| `pull` (blocking), `out` with autopull | the TX FIFO is empty |
| `push` (blocking), `in` with autopush | the RX FIFO is full |
| `in pins`, `out pins`, `set pins` with the line coder on | a whole bit period has not passed since the previous line operation ([line-coder.md](line-coder.md)) |
| any instruction | never otherwise |

During a stall the side-set value of the stalled instruction is already
driven and nothing else changes; the delay starts when the instruction
completes. This is what makes timing exact: the number of steps between two
pin events is a property of the program, which
[`ferisc::timing`](programs.md#timing-contracts) checks statically.

## Encoding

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
| 3 | `time` | the shared clock has reached the deadline in Y (polarity 1, index 0) |

`wait 1 time 0` holds once `time - Y`, taken modulo 2^32 as a signed
number, is 0 or more: a deadline can be up to 2^31 cycles ahead (35 s at
60 MHz), and the clock may wrap. With `CLKDIV` 0 the wait completes in the
cycle where the clock equals Y; with a divider, on the first step from then
on. The next instruction runs one step later, and its pin write reaches the
pad one clock after that. If it completes a step or more after the deadline (with
`CLKDIV` 0: in any cycle but the deadline's own), it sets the late flag
`FDEBUG[4 + n]`, whatever the cause: the program came late, the host used
the program memory or stopped the state machine. A wait that `wait_timeout`
ends does not set it before the deadline. Polarity 0 waits while the deadline
has passed and has no use; the assembler refuses it.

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
(OUT group), 5 `pc` (jump to the low 8 bits of the shifted data, any
address), 6 `isr` (also sets `isr_count = count`). Code 7 is reserved and
discards the data.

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

Operations: 0 none, 1 `~` (invert), 2 `::` (bit reverse), 3 none. Operation 3
with source 3 reads the shared clock (`mov y, time`): the system clock cycles
since reset, modulo 2^32, whatever the clock divider.

Destinations: 0 `pins` (OUT group), 1 `x`, 2 `y`, 3 `crc` (see the line
coder), 5 `pc`, 6 `isr` (and `isr_count = 0`), 7 `osr` (and
`osr_count = 0`). Code 4 discards.

### `irq index` and `irq clear index`

Sets or clears one of eight IRQ flags shared by all state machines and the
host. The host sees all eight flags in the `IRQ` register.

### `set destination, value`

Destinations: 0 `pins` (SET group), 1 `x`, 2 `y`, 4 `pindirs` (SET group).
`X` and `Y` are zero-extended. Other codes do nothing.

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
page boundary.


## Operand codes at a glance

| Code | `jmp` if | `wait` source | `in` source | `out` destination | `mov` source | `mov` destination | `set` destination |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | always | GPIO (absolute) | pins | pins | pins | pins | pins |
| 1 | `X == 0` | IN pin | X | X | X | X | X |
| 2 | `X-- != 0` | IRQ flag | Y | Y | Y | Y | Y |
| 3 | `Y == 0` | shared clock reached Y | zeros | discard | zeros (`time` with operation 3) | CRC | none |
| 4 | `Y-- != 0` | | zeros | pindirs | CRC | discard | pindirs |
| 5 | `X != Y` | | zeros | PC | TX empty | PC | none |
| 6 | pin / IRQ | | ISR | ISR | ISR | ISR | none |
| 7 | `OSR` not empty | | OSR | discard | OSR | OSR | none |

`mov` operations (`[4:3]`): 0 none, 1 invert (`~`), 2 bit reverse (`::`),
3 none, except with source 3, which then reads the shared clock.
