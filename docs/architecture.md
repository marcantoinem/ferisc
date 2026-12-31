# Architecture

ferisc is a programmable protocol engine: four small state machines (SM0 to
SM3) that run programs from writable memories and drive pins with
cycle-exact timing. UART, SPI, I2C, CAN, USB, 10BASE-T and the other
protocols of [programs.md](programs.md) are programs, not logic, so the chip
can learn protocols after fabrication. The programming model is close to the
RP2040 PIO ([differences](#compared-with-the-rp2040-pio)), extended where
real protocols needed it: a line coder per state machine, 256-word program
memories, a fractional clock divider, FIFO links between state machines and
bounded waits.

This page explains how the parts fit together. The references are separate:

| Page                                   | Content                                                        |
| -------------------------------------- | -------------------------------------------------------------- |
| [isa.md](isa.md)                       | The instruction set, encoding and registers of a state machine |
| [line-coder.md](line-coder.md)         | Stuffing, NRZI, Manchester, CRC and clock recovery             |
| [host-interface.md](host-interface.md) | The SPI port, the register map, FIFOs and the load sequence    |
| [frontend.md](frontend.md)             | Writing programs in Rust                                       |
| [programs.md](programs.md)             | The protocol programs and how each is tested                   |
| [decisions.md](decisions.md)           | Why the chip is built this way                                 |

## Block diagram

```
        host SPI: SCK ui[0], CS ui[1], MOSI ui[2], MISO uo[7]
        (quad mode adds lanes on ui[5:3] and uo[6:4])
                              │
                 ┌────────────┴────────────┐
                 │  host port (SCK domain) │  chip/sv/ferisc_spi.sv
                 ├─────────────────────────┤
                 │  register file, 8 IRQ   │  chip/src/host.spade, chip/src/core.spade
                 │  flags, FIFO link bus   │
                 └──┬──────┬──────┬──────┬─┘
     program,       │      │      │      │     TX and RX FIFOs,
     config         │      │      │      │     8 x 32 bits each
              ┌─────┴┐ ┌───┴──┐ ┌─┴────┐ ┌┴─────┐
              │ SM0  │ │ SM1  │ │ SM2  │ │ SM3  │  chip/src/sm.spade
              │coder │ │coder │ │coder │ │coder │  line coder each
              ├──────┤ ├──────┤ ├──────┤ ├──────┤
              │imem0 │ │imem1 │ │imem2 │ │imem3 │  256 x 16 SRAM each
              └──┬───┘ └──┬───┘ └──┬───┘ └──┬───┘
                 └────────┴───┬────┴────────┘
                     pin merge (SM3 wins)
                              │
         uio[7:0] bidirectional, uo[6:0] out, ui[7:3] in
```

Each state machine has:

| Part           | Size                                                  | Details                                              |
| -------------- | ----------------------------------------------------- | ---------------------------------------------------- |
| Program memory | 256 x 16 bits, IHP SRAM macro                         | 8 pages of 32 words ([isa.md](isa.md#jmp-cond-addr)) |
| Registers      | `X`, `Y`, `ISR`, `OSR`: 32 bits                       | [isa.md](isa.md#state-machine-registers)             |
| FIFOs          | TX and RX, 8 words of 32 bits each, in latches        | [host-interface.md](host-interface.md#fifos)         |
| Clock divider  | 16.8 fractional                                       | [Timing](#timing)                                    |
| Pin groups     | OUT, SET, SIDE, IN over 16 GPIOs                      | [Pins](#pins)                                        |
| Line coder     | stuffing, NRZI, Manchester, CRC up to 32 bits, resync | [line-coder.md](line-coder.md)                       |

Shared by all four: a 32-bit clock that counts system clock cycles (`mov
y, time` stamps an event, `wait 1 time` acts at a set time), eight IRQ flags (also readable and writable by the
host), the host port, and the pin merge.

## Clocks and reset

The chip has two clocks:

- `clk`, the system clock, 60 MHz on the Tiny Tapeout board. Everything but
  the host port's shifter runs on it.
- `SCK`, the host's SPI clock, up to the speed of `clk`. Only the port's
  shift register and edge counter run on it; three events cross to `clk`
  through two-flop synchronisers ([host-interface.md](host-interface.md#transactions)).

`rst_n` resets the registers synchronously to `clk`. The SCK-side flops of
the port have asynchronous resets: CS high clears the bit counter and shift
state, `rst_n` the rest. After reset every state machine is
disabled, all GPIOs are inputs and the configuration has the values listed
in [host-interface.md](host-interface.md#register-reference).

## Pins

### Tiny Tapeout pads

| Pad        | Use                                  |
| ---------- | ------------------------------------ |
| `ui[0]`    | Host SPI SCK                         |
| `ui[1]`    | Host SPI CS (active low)             |
| `ui[2]`    | Host SPI MOSI                        |
| `ui[7:3]`  | General inputs, GPIO input 8 to 12   |
| `uo[6:0]`  | General outputs, GPIO output 8 to 14 |
| `uo[7]`    | Host SPI MISO                        |
| `uio[7:0]` | Bidirectional, GPIO 0 to 7           |

In host quad mode (`HOST_CFG[0]`), `ui[5:3]` carry host data lanes 3 to 1
in and `uo[6:4]` carry them out instead of GPIO output 12 to 14. The state
machines still see `ui[5:3]` as GPIO inputs 8 to 10, so programs must not
use them while quad mode is on.

### GPIO numbering

State machines see a 16-bit GPIO space. Input and output vectors are
separate, because the Tiny Tapeout pads are split into inputs, outputs and
bidirectional pins.

| GPIO    | Output drives                        | Input reads                                                 |
| ------- | ------------------------------------ | ----------------------------------------------------------- |
| 0 to 7  | `uio_out[n]`, enabled by `uio_oe[n]` | `uio_in[n]` (the pad, so it also reads back a driven value) |
| 8 to 12 | `uo_out[n-8]`                        | `ui_in[n-5]`                                                |
| 13, 14  | `uo_out[n-8]`                        | 0                                                           |
| 15      | nothing                              | 0                                                           |

Pin directions (`PINDIRS`) only matter for GPIO 0 to 7. Open-drain signals
such as I2C SDA and SCL are written by driving 0 and switching direction:
`set pins, 0` once, then `set pindirs, 1` to pull low and `set pindirs, 0`
to release.

All GPIO outputs and directions are reset to 0 (inputs).

### Pin groups

Each state machine has four pin groups, set in `PINCTRL`. Every group wraps
around modulo 16.

| Group | Base        | Count                 | Used by                               |
| ----- | ----------- | --------------------- | ------------------------------------- |
| OUT   | `out_base`  | `out_count` (0 to 16) | `out pins`, `out pindirs`, `mov pins` |
| SET   | `set_base`  | `set_count` (0 to 5)  | `set pins`, `set pindirs`             |
| SIDE  | `side_base` | `side_count` (0 to 5) | side-set field of every instruction   |
| IN    | `in_base`   | always 16             | `in pins`, `mov x, pins`, `wait pin`  |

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
(`CLKDIV = 0x00C40008`, 9.765625 cycles). `ferisc::ClockDivider`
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

## Compared with the RP2040 PIO

The encoding and most semantics follow the PIO, so a PIO program usually
translates line by line. What differs:

|                        | RP2040 PIO                                     | ferisc                                                                                           |
| ---------------------- | ---------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| State machines         | 2 blocks of 4                                  | 4                                                                                                |
| Program memory         | 32 instructions shared by the 4 SMs of a block | 256 words per state machine, `jmp` within a 32-word page                                         |
| `out pc`, `mov pc`     | 5-bit address                                  | 8-bit address, any page                                                                          |
| FIFOs                  | 4 words each way, joinable to 8                | 8 words each way, plus [FIFO links](host-interface.md#fifo-link) between state machines          |
| Clock divider          | 16.8 fractional                                | 16.8 fractional                                                                                  |
| Pins                   | 30 GPIOs, one bidirectional vector             | 16 GPIOs, separate input and output vectors (the Tiny Tapeout pads)                              |
| Side-set               | optional per instruction (enable bit)          | every instruction of a program with side-set                                                     |
| Shared clock           | none                                           | 32 bits: timestamps, deadlines, late flags                                                       |
| `wait`                 | GPIO, pin, IRQ                                 | GPIO, pin, IRQ, the shared clock, and an optional timeout counted in X (`wait_timeout`)          |
| `jmp pin`              | a pin                                          | a pin, or an IRQ flag that a taken jump clears (`jmp_irq`)                                       |
| `irq`                  | set, clear, wait for clear, relative index     | set and clear                                                                                    |
| `mov` status           | FIFO level, configurable                       | TX FIFO empty                                                                                    |
| `out exec`, `mov exec` | yes                                            | no (the host has `EXEC`)                                                                         |
| Line coding            | none                                           | per SM: stuffing, NRZI, Manchester, CRC of 1 to 32 bits, resync ([line-coder.md](line-coder.md)) |
| Control                | memory-mapped registers of the SoC             | an SPI port, single or quad lane ([host-interface.md](host-interface.md))                        |
