# ferisc

[![ci](../../actions/workflows/ci.yaml/badge.svg)](../../actions/workflows/ci.yaml)

**A programmable protocol engine on a Tiny Tapeout chip.** Four small state
machines run programs from writable memory and drive 16 GPIOs with
cycle-exact timing, so UART, SPI, I2C, CAN, USB, 10BASE-T and more
than a hundred other protocols are software: the chip learns a new
protocol after fabrication.
The programming model follows the RP2040 PIO, with a line coder per state
machine for the framing of CAN, USB and Ethernet. Programs are Rust
functions.

ferisc is an entry for the
[Jane Street protocol emulator ASIC competition](https://blog.janestreet.com/protocol-emulator-asic-competition/),
on the IHP SG13CMOS5L shuttle of Tiny Tapeout.

## At a glance

| | | Details |
| --- | --- | --- |
| State machines | 4, each with a 256-word program SRAM, 8-word TX and RX FIFOs, a 16.8 fractional clock divider and a line coder | [architecture.md](docs/architecture.md) |
| Line coder | bit stuffing, NRZI, Manchester, CRC of any polynomial up to 32 bits, clock recovery | [line-coder.md](docs/line-coder.md) |
| Clock | 60 MHz: 10BASE-T is 3 clocks per half bit, USB full speed 5 per bit | [decisions.md](docs/decisions.md#d2-60-mhz-system-clock) |
| Host port | SPI, SCK up to the system clock, single or quad lane (240 Mbit/s raw) | [host-interface.md](docs/host-interface.md) |
| Protocols | 108 programs for 126 protocols (and 4 more on the shared clock: timestamps, outputs at a set time), each tested on the whole chip, 16 of the protocols drawn at random in two rounds after the RTL freeze | [programs.md](docs/programs.md) |
| Verification | 448 tests, most of them on the whole chip, outside decoders on 106 of the 108 programs (sigrok on 89, Wireshark and pinned community sigrok decoders on 17 more), 18 formal proofs covering every block (the whole instruction set, the deadlines of the shared clock, the timing of every program and the host clock crossing included), timing contracts checked on every path while compiling (a late program does not compile) and again by the loader, the walk behind them proved on the RTL for each of the 108 programs, two held-out rounds of protocols drawn from sealed lists (8 of 8 read by sigrok each time), a third round of 18 drawn protocols written by AI agents from the documentation alone (14 of 18 right as handed in, 18 of 18 after one correction each), a blind round of random frames, 147 of 149 RTL mutants killed (the 2 others equivalent), formal equivalence of the final netlist and the RTL, gate-level lockstep, and SDF simulation of the final netlist at the slow, typical and fast corners | [verification.md](docs/verification.md) |
| Silicon | IHP SG13CMOS5L 130 nm, 8x4 tiles (1,724 x 711 µm), 64 % utilisation, signoff and Tiny Tapeout precheck clean under LibreLane 3.1.0.dev4 and 3.1.0 | [physical-design.md](docs/physical-design.md) |

## What it looks like

```
   host (microcontroller)
     │ SPI or quad SPI: load programs, configure, FIFO data
┌────┴─────────────────────────────────────────────────┐
│ host port · registers · IRQ flags · FIFO link        │
├─────────────┬─────────────┬─────────────┬────────────┤
│ SM0         │ SM1         │ SM2         │ SM3        │
│ 256 words   │ 256 words   │ 256 words   │ 256 words  │
│ TX/RX FIFOs │ TX/RX FIFOs │ TX/RX FIFOs │ TX/RX FIFOs│
│ line coder  │ line coder  │ line coder  │ line coder │
└─────────────┴──────┬──────┴─────────────┴────────────┘
                     │ 16 GPIOs
           the devices and buses
```

A UART transmitter, as a program:

```rust
#[program(out_count = 1, set_count = 1)]
fn uart_tx() {
    loop {
        pull(); // wait for a byte from the host
        set(pins, 0).delay(6); // start bit: 8 steps
        x = 7;
        for _ in 0..=x {
            shift_out(pins, 1).delay(6); // 8 data bits
        }
        set(pins, 1).delay(6); // stop bit
    }
}
```

`uart_tx()` returns six machine words to load into a state machine; the
fractional clock divider sets the step rate (115,200 baud x 8 here). The
programs of the chip are written the same way, with the rate, pins and
options as function parameters.

## Protocols

| Family | Protocols |
| --- | --- |
| Serial links and fieldbuses | UART (any frame), RS-485, Modbus RTU, LIN, DMX512, MIDI, S.BUS, CRSF, SDI-12, ISO 7816 smart cards, NMEA 0183, J1708, IO-Link, K-line, PROFIBUS DP, M-Bus, DMX RDM, Dynamixel, i-BUS, ARINC 429 |
| Synchronous buses | SPI (4 modes, target), quad SPI flash, Microwire, 93xx, X2444M and SDA 2506 EEPROMs, SD cards (SD bus and SPI mode), I2C controller and target, 24xx EEPROM, SMBus, MDIO, TM1637, NES/SNES and PlayStation pads, SpaceWire, SIPI over LFAST, Commodore IEC, Z80 bus |
| With the line coder | CAN, CAN FD, FlexRay, USB low and full speed, USB Power Delivery, HDLC, MIL-STD-1553B, 10BASE-T (and a 2-port bridge), Manchester, EM4100 RFID, Qi |
| Single-wire and pulse-coded | 1-Wire, DHT22, WS2812, SK6812, PS/2, HDMI CEC, DALI, Wiegand, DShot, SENT, DCC, RC PPM, SAE J1850 VPW, N64/GameCube joybus, Morse, Sega Maple Bus, PJDL (PJON), TI SDQ, DSI lighting, RFID writes (T55x7, EM4305), ISO 14443-A |
| Audio and time codes | I2S (TX, RX), TDM, PDM, S/PDIF, SMPTE LTC, IRIG-B, DCF77, AC'97 |
| Infrared, debug | NEC, RC5, SIRC, RC6, JVC, Samsung, 433 MHz OOK (EV1527, PT2262), pulse timing; JTAG (STM32 debug port), SWD, SWO/ITM, AVR ISP and PDI, Renesas AUD |
| Displays, sensors, motion | APA102, MAX7219, HD44780, ST7735, 8080 bus, 74HC595/165, SSI, BiSS-C, HX711, MAX31855, MAX6675, sigma-delta ADC, touch, keypad, PWM, stepper STEP/DIR, quadrature, Gray-code encoders, digital calipers, DS28EA00 thermometer, XY2-100 galvo, frequency counter, logic analyser |

Every row of the [catalog](docs/programs.md) says how many words and state
machines the program takes and what it is tested against.

## Documentation

| Start here | Reference | Background |
| --- | --- | --- |
| [Getting started](docs/getting-started.md): tools, tests, a first program | [Instruction set](docs/isa.md) | [Architecture](docs/architecture.md) |
| [Writing programs in Rust](docs/frontend.md) | [Host interface and registers](docs/host-interface.md) | [Design decisions](docs/decisions.md) |
| [On the demo board](docs/demo-board.md): the RP2350 host | [Tiny Tapeout datasheet](docs/info.md) | [Physical design](docs/physical-design.md) |
| [Protocol programs](docs/programs.md) | [Line coder](docs/line-coder.md) | [Verification](docs/verification.md) |
| [A spare copy of a program](docs/spare-copy.md): one stops, the pins go on | [An unknown bus, identified](docs/identify.md) | [Competition write-up](docs/writeup.md) · [Use of AI](docs/ai-statement.md) |

## Quick start

```sh
nix develop .#sim  # Spade, Verilator, Icarus, cocotb, sigrok, SymbiYosys, Rust
make test          # all Rust tests, the whole-chip ones included
make formal        # the SymbiYosys proofs
make formal-programs  # the timing of each of the 112 programs, on the RTL
make tt-test       # cocotb on the Tiny Tapeout top level (Icarus)
make host-test     # the MicroPython host of the demo board against the RTL
make identify-test # unknown buses identified by the host on the RTL
make tt-lockstep   # latch memories against flop memories, cycle by cycle
make tt-sources    # compile Spade and export chip/sv/ferisc.sv for Tiny Tapeout
make replay        # every claim of the docs replayed, one line of result each
nix develop .#web -c make web-test  # build the browser simulator and test it
```

`make replay` (`chip/test/replay.sh`) checks the held-out draw against its
sealed hashes and reruns the tests, the held-out protocols and the blind
round under sigrok, the timing contracts and the loader's refusals, and the
formal proofs, then prints what it measured; `BLIND_SEED=<value>` draws the
blind round from a value of your choice, and `NETLIST=... LIBERTY=...` adds
the formal equivalence of a routed netlist, `RUN_DIR=<hardening run>` its SDF simulation at three corners.

In `software/`, `cargo test --test protocols serial::` runs one family of
protocol tests;
[getting-started.md](docs/getting-started.md) walks through the rest.

## Repository

One folder per project:

| Path | Content |
| --- | --- |
| `chip/` | The chip, and all that builds and checks it |
| `chip/src/` | The RTL in Spade: `sm/` (one state machine: `main.spade` has its registers and the order of the work, with one module each for decoding, conditions, shift registers, `mov`, pins, IRQ flags and the line coder), `core/` (four of them: register map, configuration registers and FIFOs, program memory port, FIFO link, pads, status registers), `host.spade` (host SPI port, system clock side), `main.spade` and `fpga.spade` (Tiny Tapeout and PYNQ-Z2 top levels) |
| `chip/sv/` | SystemVerilog: `ferisc.sv` (generated by `make tt-sources`, not committed; the CI publishes it as the `rtl` artifact), `ferisc_spi.sv` (the flops SCK clocks), `ferisc_ram.sv` (program SRAM wrapper and the latch storage of the FIFOs) |
| `chip/harness/` | The simulated chip and its host: SPI transactions, a spare copy of a program ([spare-copy.md](docs/spare-copy.md)), the reference model of the line coder. Its `tests/` are the whole-chip tests (`tests/protocols/` has one module per protocol family) |
| `chip/formal/` | SymbiYosys proofs and mutation testing |
| `chip/test/` | cocotb test (RTL and gate level), lockstep comparisons, SDF simulation, netlist equivalence, `replay.sh` |
| `chip/layout/` | Timing constraints, power grid and hardening scripts. `odb_stripes.py` is from the [Tiny Tapeout SRAM example](https://github.com/TinyTapeout/ttihp-cmos5l-sram-example), unchanged |
| `chip/fpga/` | PYNQ-Z2 constraints and Vivado scripts |
| `software/` | The Cargo workspace: `ferisc` (Rust frontend `#[ferisc::program]`, the protocol programs, text assembler), `ferisc-core` (instruction set and configuration types), `ferisc-macros` (the frontend's macros). `chip/harness` is a member too |
| `firmware/` | MicroPython driver and first test for the RP2350 of the demo board; its tests against the RTL in `firmware/test/` |
| `web/` | Browser simulator of the real RTL (Verilator + emscripten): programs in Rust (built with cargo by a self-hosted server, `web/server`) or assembly, a test that reruns as you type (stimulus, waveforms, protocol decoders, checks), a debugger, see [web/README.md](web/README.md) |
| `heldout/` | The held-out rounds: sealed protocol pools, draws and results. Dated results keep the paths of their time |
| `docs/` | Documentation |

Tiny Tapeout's tools look for `info.yaml`, `src/config.json` and
`docs/info.md` at these places, and LibreLane loads
`librelane_plugin_sram_pdn.py` from the folder it runs in. Paths in
`info.yaml` and `dir::` paths in the settings are relative to `src/`.

## Building the layout

CI builds the layout with Tiny Tapeout's
[tt-gds-action](https://github.com/TinyTapeout/tt-gds-action/tree/ttihp27a)
and LibreLane 3.1.0.dev4, as Tiny Tapeout recommends for designs with the
IHP SRAM. The RTL is frozen, so the whole pipeline (tests, layout,
precheck, gate-level test, datasheet) runs only on a pushed tag or a manual
run, on the project's own runners, or on GitHub-hosted runners when the
repository variable `FERISC_RUNNERS` is `hosted`.

Locally, `nix develop` adds LibreLane and `make gds` runs it; see
[physical-design.md](docs/physical-design.md#building-the-layout) for the
PDK setup, the precheck (`make gds-check`), the gate-level lockstep, and
the difference between the flake's LibreLane and CI's.

## PYNQ-Z2

The separate `pynq_top` in `chip/src/fpga.spade` runs the same core on a PYNQ-Z2
(125 MHz board oscillator, 62.5 MHz generated core clock):

```sh
make project     # Compile Spade and create the Vivado project
make gui         # Create the project and open it in Vivado
make bitstream   # Synthesize, implement, check timing, and write the bitstream
make hardware    # Discover the connected xc7z020 over JTAG
make program     # Build and program the connected FPGA (volatile)
```

See the [PYNQ-Z2 testing guide](docs/fpga-testing.md) for the SPI test sequence,
JTAG captures, and timing results.

Licensed under [Apache-2.0](LICENSE).
