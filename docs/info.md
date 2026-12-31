## How it works

ferisc is a programmable protocol engine. Four state machines (SM0 to SM3)
run programs that the host loads over SPI, so serial protocols are
software: UART (any frame, RS-485 with driver enable), SPI (modes 0 to 3,
master and target), I2C (controller and target), 1-Wire, CAN and CAN FD,
LIN, FlexRay, SAE J1850 VPW, USB low and full speed, HDLC, 10BASE-T
Ethernet and its MDIO, MIL-STD-1553B, ISO 7816 smart cards, SD cards (SD
bus and SPI mode), ARINC 429, SpaceWire, IO-Link, PROFIBUS DP, M-Bus,
K-line, J1708, NMEA 0183, JTAG, SWD and SWO/ITM, NES, SNES, PlayStation,
N64 and GameCube controllers, EM4100 RFID, Qi, DCF77, XY2-100 galvos,
PS/2 (both ways), infrared remotes (NEC, RC5, SIRC, RC6, JVC, Samsung,
with the carrier), 433 MHz OOK remotes,
HDMI CEC, DMX512 (both ways), DALI, Modbus RTU, SDI-12, MIDI, S.BUS,
DShot, CRSF, RC PPM, USB Power Delivery (BMC), I2S (out and in), TDM,
S/PDIF, SMPTE and IRIG-B time codes, PDM microphones, WS2812, SK6812 RGBW
and APA102 LEDs, HD44780, TM1637, MAX7219 and 8080 bus displays, quad SPI
flash, Microwire EEPROMs, MAX31855 thermocouple and HX711 scale
converters, SMBus with PEC, Manchester streams, PWM and servos, Wiegand,
DHT11/22, HC-SR04, SSI and BiSS-C encoders, 74HC595/165, key matrices,
touch keys, a sigma-delta ADC, a pattern generator and logic analyser,
DCC, SENT, clock and pulse generators, pulse timing, a frequency counter
and quadrature encoders (and their simulator) are programs, and new
protocols can be loaded after fabrication.

Each state machine has:

- its own 256-word instruction memory (an IHP SRAM macro) and an
  8-instruction ISA built for bit-banging, with cycle-exact timing;
- 32-bit scratch registers `X` and `Y`, and input and output shift
  registers `ISR` and `OSR`;
- a TX and an RX FIFO of 32-bit words to the host, 8 words deep;
- a 16.8 fractional clock divider: one step every `CLKDIV + 1` cycles of the
  60 MHz clock plus 0 to 255/256 of a cycle on average (exact 48 kHz audio
  bit clocks, odd baud rates);
- a line coder for serial lines: bit stuffing, NRZI, Manchester, a CRC (any
  polynomial up to 32 bits: CRC-5 and CRC-16 of USB, CRC-15 of CAN, CRC-17
  and CRC-21 of CAN FD, CRC-24, CRC-32 of IEEE 802.3, CRC-32C) and
  resynchronisation on the sender's edges.

Eight IRQ flags are shared by the state machines and the host.

```
          host SPI: ui[0..2] in, uo[7] out
                        |
               +--------+--------+
               |   host bridge   |  registers, IRQ flags
               +--+-----+-----+--+
                  |     |     |
         program  |   TX and RX FIFOs
                  |     |     |
            +-----+-+ +-+-----+ +-------+ +-------+
            |  SM0  | |  SM1  | |  SM2  | |  SM3  |
            | imem0 | | imem1 | | imem2 | | imem3 |
            +---+---+ +---+---+ +---+---+ +---+---+
                +---------+-------+---------+
                      pin merge (SM3 wins)
                              |
               uio[7:0], uo[6:0] out, ui[7:3] in
```

### Pins

| Pad | Use |
| --- | --- |
| `ui[0]` | Host SPI SCK |
| `ui[1]` | Host SPI CS (active low) |
| `ui[2]` | Host SPI MOSI |
| `ui[7:3]` | GPIO inputs 8 to 12 |
| `uo[6:0]` | GPIO outputs 8 to 14 |
| `uo[7]` | Host SPI MISO |
| `uio[7:0]` | GPIO 0 to 7, bidirectional |

The state machines see 16 GPIOs, with separate input and output vectors:

| GPIO | Output drives | Input reads |
| --- | --- | --- |
| 0 to 7 | `uio_out[n]`, enabled by `uio_oe[n]` | `uio_in[n]` |
| 8 to 12 | `uo_out[n-8]` | `ui_in[n-5]` |
| 13, 14 | `uo_out[n-8]` | 0 |
| 15 | nothing | 0 |

Each state machine has four pin groups, set in `PINCTRL`, that wrap around
modulo 16: OUT (`out pins`, `out pindirs`, `mov pins`), SET (`set pins`,
`set pindirs`, up to 5 pins), SIDE (the side-set field of every instruction,
up to 5 pins) and IN (`in pins`, `wait pin`, 16 pins from `in_base`).
Directions only matter for GPIO 0 to 7; open-drain lines such as I2C are
driven with `set pins, 0` once, then `set pindirs, 1` to pull low and
`set pindirs, 0` to release. When several state machines write the same
GPIO in one cycle, the highest numbered one wins. All outputs and
directions reset to 0.

Pin writes reach the pads one clock after the step. Inputs pass through a
two-flop synchroniser, so a step sees a pad as it was two clocks earlier.

In host quad mode (`HOST_CFG[0]`), `ui[5:3]` and `uo[6:4]` carry host data
lanes 3 to 1 instead of GPIOs.

### Instruction set

Instructions are 16 bits: `[15:13]` opcode, `[12:8]` side-set and delay,
`[7:0]` arguments. The top `side_count` bits of `[12:8]` are written to the
SIDE pins, the others are delay steps after the instruction. An instruction
takes one step, more when it stalls on a FIFO or a `wait`.

| Opcode | Instruction | Arguments |
| --- | --- | --- |
| 0 | `jmp cond, addr` | `[7:5]` condition, `[4:0]` address in the current 32-word page |
| 1 | `wait pol, src, index` | `[7]` polarity, `[6:5]` source: 0 GPIO, 1 IN pin, 2 IRQ flag |
| 2 | `in src, count` | `[7:5]` source, `[4:0]` bits (0 = 32) shifted into `ISR` |
| 3 | `out dst, count` | `[7:5]` destination, `[4:0]` bits (0 = 32) shifted out of `OSR` |
| 4 | `push` / `pull` | `[7]` 1 = pull, `[6]` if full / if empty, `[5]` block |
| 5 | `mov dst, op src` | `[7:5]` destination, `[4:3]` op: none, invert, bit reverse; `[2:0]` source |
| 6 | `irq` / `irq clear` | `[6]` clear, `[2:0]` flag |
| 7 | `set dst, value` | `[7:5]` destination, `[4:0]` value |

| Code | `jmp` if | `in` src | `out` dst | `mov` src | `mov` dst | `set` dst |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | always | pins | pins | pins | pins | pins |
| 1 | `X == 0` | X | X | X | X | X |
| 2 | `X-- != 0` | Y | Y | Y | Y | Y |
| 3 | `Y == 0` | zeros | discard | zeros | CRC | none |
| 4 | `Y-- != 0` | zeros | pindirs | CRC | discard | pindirs |
| 5 | `X != Y` | zeros | PC | TX empty | PC | none |
| 6 | pin | ISR | ISR | ISR | ISR | none |
| 7 | `OSR` not empty | OSR | discard | OSR | OSR | none |

`jmp` condition 6 tests the `jmp_pin` input, or an IRQ flag with `jmp_irq`
(below). Conditions 2 and 4 jump when the register is not 0 and then
decrement it; a register of 0 stays 0. The `mov` source TX empty reads all ones when the TX FIFO is empty.

Autopush and autopull (`SHIFTCTRL`) move words between the shift registers
and the FIFOs at a threshold without an instruction. With `tx_link`
(`SHIFTCTRL[4]`) the TX FIFO of a state machine is fed by the RX FIFO of
state machine `SHIFTCTRL[6:5]` instead of the host, so state machines pass
words to each other on the chip, in a chain or both ways. A program wraps from
`wrap_top` to `wrap_bottom` without a jump. With `jmp_irq` (`EXECCTRL[20]`),
`jmp pin` tests IRQ flag `jmp_pin[2:0]` and a taken jump clears it, so a
program can poll an event without losing its timing. With `wait_timeout`
(`EXECCTRL[21]`), X bounds every `wait`: each step without the condition
counts X down, and the wait gives up once X is 0, so `jmp !x` right after
it catches a timeout (X = n waits at most n steps; on the step it gives up,
the condition is ignored and `wait 1 irq` leaves the flag set).

### Line coder

With `tx_code` or `rx_code` set in `CODECTRL`, `out pins, 1` sends one coded
bit (and its complement on the second OUT pin, for a differential pair),
`in pins, 1` receives one, and `set pins` sends a raw level such as a
delimiter. Each of these waits until a whole bit period (`bit_steps + 1`
steps) has passed since the previous one, so the instructions in between
do not move the bit edges. The coder inserts and removes stuff bits
(after `stuff_len` equal levels, or ones), codes NRZI or Manchester, steps
the CRC on every data bit (`mov crc, src` loads it, `mov dst, crc` reads it
in sending order), and with `resync` re-centres the sample point on every
input edge. A stuff error or a Manchester bit without a mid-bit edge sets
IRQ flag `4 + n` for state machine `n`.

### Host interface

SPI mode 0, most significant bit first. The port is clocked by SCK itself,
which need not be related to the system clock and may be as fast as it is
(60 MHz). A transaction is a command byte, `[7]` 1 for a write and `[6:0]`
the address, then 32-bit words; a read has 8 dummy SCK cycles between the
command and the first word. The address increments after each word, except
on FIFO addresses. In quad mode (`HOST_CFG[0] = 1`) everything moves 4 bits
per SCK edge, most significant nibble first: the command byte in 2 cycles,
6 dummy cycles on a read, each word in 8.

MOSI is sampled on the rising edge of SCK (stable from 4 ns before it to
2 ns after it; a mode 0 host changes it on the falling edge). MISO changes after a rising edge
and keeps its value until the next one, where the host samples it (later by
the delay of the pads when SCK is fast). CS stays high for at least 4
system clocks between transactions, and a write takes effect within 4
system clocks of its last SCK edge; a write to `HOST_CFG` ends its
transaction.

The port fetches a read word ahead: the first within 4 system clocks of the
command, each next one when the host samples the first bit of the current
one. That first bit is also when a word counts as read: an RX FIFO pops
then, and a word that was fetched but never clocked stays in its FIFO.

| Address | Name | Access | Content |
| --- | --- | --- | --- |
| 0x00 to 0x1F | `INSTR[n]` | RW | Instruction memory window, word `32 * page + n` of the memories chosen by `IMEM_PAGE` |
| 0x20 | `CTRL` | RW | `[3:0]` SM enable; `[7:4]` SM restart (write 1) |
| 0x21 | `FSTAT` | R | `[3:0]` RX full, `[11:8]` RX empty, `[19:16]` TX full, `[27:24]` TX empty |
| 0x22 | `IRQ` | RW | `[7:0]` IRQ flags, write 1 to clear |
| 0x23 | `IRQ_FORCE` | W | Write 1 to set IRQ flags |
| 0x24 | `PADOUT` | R | `[15:0]` GPIO outputs, `[31:16]` directions |
| 0x25 | `PADIN` | R | `[15:0]` GPIO inputs |
| 0x26 | `ID` | R | `0x4652000C` |
| 0x27 | `FDEBUG` | RW | Sticky, write 1 to clear: `[3:0]` host read an empty RX FIFO, `[7:4]` a `wait 1 time` of the SM completed a step or more after its deadline, `[11:8]` SM stalled on a full RX FIFO or dropped a word, `[19:16]` host wrote a full TX FIFO, `[27:24]` SM stalled on an empty TX FIFO |
| 0x28 + n | `TXF[n]` | W | Push to the TX FIFO of SM n |
| 0x2C + n | `RXF[n]` | R | Pop from the RX FIFO of SM n (0 when empty) |
| 0x30 + 4n | `CLKDIV[n]` | RW | `[15:0]` clock divider (whole cycles - 1), `[23:16]` fraction in 1/256 cycle: one step every `[15:0] + 1 + [23:16] / 256` cycles on average |
| 0x31 + 4n | `EXECCTRL[n]` | RW | `[7:0]` wrap_bottom, `[15:8]` wrap_top, `[19:16]` jmp_pin, `[20]` jmp_irq, `[21]` wait_timeout |
| 0x32 + 4n | `SHIFTCTRL[n]` | RW | `[0]` autopush, `[1]` autopull, `[2]` in right, `[3]` out right, `[4]` tx_link, `[6:5]` its source SM, `[12:8]` push threshold, `[20:16]` pull threshold (0 = 32) |
| 0x33 + 4n | `PINCTRL[n]` | RW | `[3:0]` out_base, `[8:4]` out_count, `[12:9]` set_base, `[15:13]` set_count, `[19:16]` side_base, `[22:20]` side_count, `[27:24]` in_base |
| 0x40 + n | `PC[n]` | R | Program counter of SM n |
| 0x44 + n | `EXEC[n]` | W | Run `[15:0]` as the next instruction of SM n, even when it is disabled |
| 0x48 + n | `CODECTRL[n]` | RW | `[0]` tx_code, `[1]` rx_code, `[2]` nrzi, `[3]` stuff_ones, `[6:4]` stuff_len, `[7]` resync, `[12:8]` bit_steps, `[13]` manchester |
| 0x4C | `IMEM_PAGE` | RW | `[2:0]` page seen at `INSTR`, `[7:4]` memories that `INSTR` writes. Reset `0xF0` |
| 0x4D | `HOST_CFG` | RW | `[0]` quad mode |
| 0x4E | `TIME` | R | Shared clock: system clock cycles since reset, modulo 2^32 |
| 0x50 + n | `CRCPOLY[n]` | RW | Polynomial of the CRC, of any width up to 32 bits, top-aligned, without its leading term: `0x80050000` for CRC-16 `0x8005`. Reset `0x04C11DB7` (CRC-32 of IEEE 802.3) |

After reset every state machine is disabled with `CLKDIV = 0`,
`wrap_top = 31`, both shifts to the right and both thresholds 32. A write to
`INSTR` at reset reaches all four memories.

## How to test

1. Hold `rst_n` low for a few clock cycles, then release it. All GPIOs are
   inputs.
2. From the RP2350, use SPI mode 0 on `ui[0]` (SCK), `ui[1]` (CS),
   `ui[2]` (MOSI) and `uo[7]` (MISO), at any SCK up to the system clock.
   `firmware/` in the repository has a MicroPython driver; its `demo.main()`
   does the steps below and a UART loopback.
3. Read `ID`: send `0x26` and a dummy byte, then clock 32 bits. MISO
   returns `0x4652000C`.
4. Load a 115,200 baud UART transmitter on SM0, with TX on GPIO 8
   (`uo[0]`):
   - write `0x80`, then the 6 instructions `0x80A0 0xE600 0xE027 0x6601
     0x0043 0xE601` (`INSTR[0..5]`);
   - write `0xB0`, then `0x1B0040 0x500 0xC 0x3018` (`CLKDIV`,
     `EXECCTRL`, `SHIFTCTRL`, `PINCTRL` of SM0: one step every 65 + 27/256
     clocks, 8 steps per bit, wrap 0 to 5, shift right, OUT and SET on
     GPIO 8);
   - write `0xC4`, then `0xE001` (`EXEC[0]`: `set pins, 1`, the idle level);
   - write `0xA0`, then `0x1` (`CTRL`: enable SM0).
5. Write bytes to `TXF[0]` (command `0xA8`, one byte per word). They come
   out of `uo[0]` at 115,200 baud (within 20 ppm), 8N1.

The program is:

```
.wrap_target
    pull
    set pins, 0 [6]     ; start bit
    set x, 7
    out pins, 1 [6]     ; data bits, LSB first
    jmp x-- 3
    set pins, 1 [6]     ; stop bit
.wrap
```

Programs do not have to be written by hand. The `ferisc` Rust crate in the
repository turns Rust functions into programs, together with their state
machine settings, and ships complete programs, each tested on the whole
chip: UART, SPI master and target, I2C controller and target (with clock
stretching and repeated START), 1-Wire controller, a CAN node that
checks the CRC and acknowledges, a USB low-speed device on two state
machines (it runs next to Ethernet), an HDLC framer, a 10BASE-T Ethernet
node on two state machines (two of them make a 2-port bridge), MIL-
STD-1553B on both redundant buses at once, JTAG and SWD debug probes,
PS/2 and NEC infrared receivers, DMX512, I2S, WS2812 LEDs and a
quadrature encoder counter. None of them has dedicated logic in the
chip.

```rust
#[program(out_count = 1, set_count = 1)]
pub fn tx(steps_per_bit: u8) {
    let hold = steps_per_bit - 2;
    loop {
        pull();
        set(pins, 0).delay(hold);  // start bit
        x = 7;
        for _ in 0..=x {
            shift_out(pins, 1).delay(hold);
        }
        set(pins, 1).delay(hold);  // stop bit
    }
}

let uart = tx(8);  // the 6 words above
let pins = Pins { out_base: 8, set_base: 8, ..Pins::default() };
let regs = uart.registers_at(60_000_000, step_hz(115_200, 8), pins);  // CLKDIV 0x1B0040
```

The full documentation is in the repository:

- [getting-started.md](https://github.com/marcantoinem/ferisc/blob/master/docs/getting-started.md):
  from a clone to a program on the simulated chip;
- [demo-board.md](https://github.com/marcantoinem/ferisc/blob/master/docs/demo-board.md):
  the MicroPython host for the RP2350;
- [architecture.md](https://github.com/marcantoinem/ferisc/blob/master/docs/architecture.md):
  the parts of the chip, the pins, the timing;
- [isa.md](https://github.com/marcantoinem/ferisc/blob/master/docs/isa.md) and
  [host-interface.md](https://github.com/marcantoinem/ferisc/blob/master/docs/host-interface.md):
  the instruction set, the register map, the SPI protocol;
- [line-coder.md](https://github.com/marcantoinem/ferisc/blob/master/docs/line-coder.md):
  stuffing, NRZI, Manchester, CRC;
- [programs.md](https://github.com/marcantoinem/ferisc/blob/master/docs/programs.md):
  the 108 protocol programs and their tests;
- [frontend.md](https://github.com/marcantoinem/ferisc/blob/master/docs/frontend.md):
  writing programs in Rust;
- [verification.md](https://github.com/marcantoinem/ferisc/blob/master/docs/verification.md)
  and [physical-design.md](https://github.com/marcantoinem/ferisc/blob/master/docs/physical-design.md):
  how it is checked, and the layout.

## External hardware

Nothing for the UART test except a USB-UART adapter on `uo[0]` (GPIO 8).
Other protocols use a Pmod on the bidirectional header (GPIO 0 to 7), the
outputs `uo[6:0]` (GPIO 8 to 14) and the inputs `ui[7:3]` (GPIO input 8 to
12), with the usual line drivers: a CAN transceiver, USB series resistors, an
RS-485 driver for DMX512, an IR receiver module for NEC, pull-ups for I2C
and 1-Wire (which must sit on GPIO 0 to 7, the only pins with a direction),
or for 10BASE-T the isolation transformers and a comparator on the receive
pair.
