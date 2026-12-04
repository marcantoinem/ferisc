## How it works

ferisc is a programmable protocol engine. Four state machines run programs
from their own 256-word instruction memories (one SRAM each) that the host
writes over SPI. Each
state machine has an 8-instruction ISA built for bit-banging: it drives and
samples pins with cycle-exact timing, shifts data through 32-bit shift
registers, and exchanges words with the host through TX and RX FIFOs (8 words deep on SM0/SM1, 4 on SM2/SM3).
UART, SPI and I2C are programs, so new protocols can be loaded after
fabrication.

The full ISA, pin map and register map are in `docs/architecture.md` in the
repository.

## How to test

1. Hold `rst_n` low for a few clock cycles, then release it. All GPIOs are
   inputs and low.
2. From the RP2350, talk SPI mode 0 on `ui[0]` (SCK), `ui[1]` (CS, active
   low), `ui[2]` (MOSI) and `uo[7]` (MISO), with SCK at most clk / 8.
3. Read register `0x26`: it returns `0x46520006`.
4. Write a program to addresses `0x00` to `0x1F`, configure a state machine
   (`0x30` to `0x3F`), and enable it in `CTRL` (`0x20`).

The repository's Rust tests (`make test`) show complete UART TX, UART RX and
SPI master programs with their host-side setup.

## External hardware

Any Pmod on the bidirectional header (GPIO 0 to 7), plus the dedicated
outputs `uo[6:0]` (GPIO 8 to 14) and inputs `ui[7:3]` (GPIO input 8 to 12).
A USB-UART adapter on GPIO 8 is enough to see the UART transmitter.
