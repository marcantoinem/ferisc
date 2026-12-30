# Design decisions

Why ferisc is built the way it is. Each entry gives the decision, the
reason, the evidence it rests on and what was tried instead. "Layout run"
means a full LibreLane flow on the 8x4 tile; the numbers come from those
runs. Entries are grouped by subject, newest last within a group.

Contents: [Architecture](#architecture) · [Host interface](#host-interface) ·
[Memories and FIFOs](#memories-and-fifos) · [Physical design](#physical-design) ·
[Software](#software)

## Architecture

### D1. Protocols are programs, not hardware blocks

**Decision.** Four state machines with a small PIO-like instruction set run
every protocol; the only protocol-specific hardware is a generic line coder
per state machine (D3).

**Why.** The competition asks for a protocol emulator. A fixed UART, SPI
and I2C would cover three protocols; a programmable engine covers every
protocol a program fits, including ones written after the chip is made.
The PIO model is known, documented and proven on the RP2040, so its
programs translate line by line ([architecture.md](architecture.md#compared-with-the-rp2040-pio)).

**Evidence.** 108 programs for 126 protocols run on the whole-chip
simulation ([programs.md](programs.md)).

### D2. 60 MHz system clock

**Decision.** 60 MHz rather than the 50 MHz of the first layouts.

**Why.** 10BASE-T sends 20 Mbaud Manchester: at 60 MHz a half bit is
exactly 3 cycles, at 50 MHz it is 2.5 and cannot be produced. USB full
speed (12 Mbit/s) is also exactly 5 cycles per bit.

**Cost.** The SRAM read paths had to be tightened (D8) and the flow tuned
for setup at the slow corner; the final layout meets setup at every corner
with +1.07 ns on the worst path that does not end on a latch.

### D3. A line coder in each state machine

**Decision.** Bit stuffing, NRZI, Manchester, CRC of 1 to 32 bits and a
resynchronising sampler sit between each state machine's shift registers
and its pins ([line-coder.md](line-coder.md)).

**Why.** CAN, USB, HDLC and Ethernet need these on every bit. In software
they cost several instructions per bit, which the bit periods of USB or
Ethernet do not leave; in hardware they cost a few hundred cells per state
machine and keep programs short.

**Evidence.** `crates/ferisc-harness/tests/coder.rs` checks the coder against a separate model;
CAN, USB and 10BASE-T run on it in the protocol tests.

### D4. One CRC polynomial register per state machine

**Decision.** `CRCPOLY` holds any polynomial up to 32 bits; it replaced
both a fixed 16-bit field in `CODECTRL` and a "use the 802.3 polynomial"
bit.

**Why.** Full CRC support (CAN FD CRC-17 and CRC-21, CRC-32C, CRC-24...)
with one register instead of two places that held a polynomial. The
synthesis area went down by 6,235 µm², which helped the final design route.

**Evidence.** A SymbiYosys proof shows the CRC equals the textbook CRC for
every polynomial of 1 to 32 bits ([formal/README.md](../formal/README.md)).

### D5. A fractional clock divider

**Decision.** `CLKDIV` is 16.8: integer part and 1/256 steps.

**Why.** With an integer divider of 60 MHz, 115,200 baud is 0.8 % off, and
I2S at 48 kHz, WS2812 at 800 kHz or NEC infrared are not exact either.
With the fraction they are within tens of ppm. The divider is a host
register, not an instruction, because the right value depends on the
board's clock and the rate the user wants; the frontend computes it
(`ferisc::ClockDivider`).

### D6. Bounded waits and IRQ jumps

**Decision.** `wait` can time out after X steps (`EXECCTRL` bit 21), and
`jmp pin` can test an IRQ flag and clear it.

**Why.** A receiver for PS/2, NEC or 1-Wire must notice a device that stops
answering instead of hanging; a pure PIO program would need a second state
machine as a watchdog. The IRQ jump lets two state machines hand over a
frame without polling loops.

## Host interface

### D7. The SPI port runs on the host's clock

**Decision.** The shift register of the host port is clocked by SCK, not
sampled with the system clock. Three toggles and held data cross to the
system clock through synchronisers.

**Why.** A sampled port needs SCK at most clk/4 to clk/6. Clocking by SCK
lets the host run SCK up to the system clock: 60 Mbit/s on one lane,
240 Mbit/s in quad mode, which streaming 10BASE-T needs.

**Evidence.** `host_port_at_every_sck_speed` runs the port from clk to
clk/7, both phases, single and quad; STA checks the SCK domain and finds no
path between the two clocks. The first layout asked zero hold time on the
SPI inputs: repair put up to five delay cells on them and they missed
setup. The SDC now states that a mode 0 host changes MOSI on the falling
edge (2 ns hold).

**Rejected.** clk/6 with no RTL change (kept as fallback during the work),
clk/4 with a bypass of the first bit.

### D8. A FIFO link on the host bus

**Decision.** A TX FIFO can be fed by any RX FIFO (`SHIFTCTRL`), words
travel on the host write bus one cycle in four.

**Why.** Pipelines of two state machines (receive then transmit, the
Ethernet bridge) without the host copying each word.

**Rejected.** A 4x4 crossbar: +927 cells and global routing overflow of
1,624 against 145 for the bus version. Joining TX and RX into one 16-word
FIFO: hold failures on the bank latches that no constraint fixed.

## Memories and FIFOs

### D9. Program memory in SRAM macros, one per state machine

**Decision.** Each state machine has its own IHP 256x16 single-port SRAM
(28,127 µm²), 112,508 µm² for the four.

**Why.** The earlier latch memory held 32 shared words. 256 words per state
machine hold real protocol programs (a CAN node or a 10BASE-T receiver)
and several programs at once. One macro shared by four state machines
cannot give each one instruction per cycle.

**Cost.** The SRAMs must sit along the bottom edge: in the corners, global
routing overflowed by 18,309. Their clock arrives later than the flops'
after routing, which the SDC compensates with a targeted hold margin (D13).

### D10. FIFOs in latches, 8 words everywhere

**Decision.** Each TX and RX FIFO is 8 words of 32 bits in latches
(`rtl/sv/ferisc_ram.sv`), on all four state machines.

**Why.** 8 words cover one Ethernet or CAN burst between host reads. A
second SRAM per state machine as a FIFO was tried and could not route
(overflow 3,000 to 10,000 in every variant).

**Evidence.** Two formal proofs (flop and latch versions) show the FIFO
never loses, duplicates or reorders a word.

### D11. Even and odd master latch banks

**Decision.** The data of a FIFO write waits in one of two master latch
banks, chosen by the parity of the write pointer; word i reads bank i mod 2.

**Why.** Consecutive writes go to words of opposite parity, so the bank a
closing word reads stays stable for a whole cycle: the hold race of a
single master latch disappears by construction, and the SDC can drop those
hold checks. Before this, one shared latch drove 1.8 mm of wire and caused
over 300 slew violations; after it, 2.

**Evidence.** The latch FIFO proof includes the bank invariant; the
simulation models stop on two same-parity writes in a row.

### D12. An explicit clock gate cell for the FIFO words

**Decision.** The word clock gates are an instance of a 2-input AND cell
(`ferisc_clock_and`), not a NAND plus inverter that synthesis chooses.

**Why.** CTS clones clock inverters to their sinks: the 64 inverters of the
FIFO word gates became 2,048 (11,100 µm²). The AND cell has no inverter to
clone.

## Physical design

### D13. Targeted hold margins rather than a global one

**Decision.** Timing repair gets extra hold uncertainty only at the SRAM
clock pins (+0.25 ns), the FIFO master latches (+0.10 ns) and the flops that
read FIFO words (+0.12 ns). The global margin stays at 0.5 ns.

**Why.** The gap between estimated and routed clock arrival concentrates on
these few hundred paths. Raising the global margin pads every short path:
at 0.55 detailed routing failed, at 0.7 it did not converge.

**Evidence.** Final hold slack at the fast corner +0.149 ns; with a
0.07 ns read margin the same design signed off at +0.074 ns.

### D14. LibreLane 3.1.0.dev4 with the IR-drop report on

See [physical-design.md](physical-design.md#why-librelane-310dev4). In
short: newer versions report a short at the SRAM that is not in the GDS,
Tiny Tapeout confirmed it is a false positive and recommends dev4 for SRAM
designs, and with dev4 the IR-drop report runs and finds every shape
connected.

### D15. AREA 0 synthesis

**Decision.** `SYNTH_STRATEGY` AREA 0 instead of AREA 3.

**Why.** With Yosys 0.71, AREA 3's netlist left the area above the right
SRAM unroutable (global routing overflow 637 against 47); AREA 0 routed
with 0 overflow there and signs off under every LibreLane version tried
(dev4, dev8 and rc1), for about one point more utilisation.

## Software

### D16. Programs written in Rust

**Decision.** Programs are Rust functions with `#[ferisc::program]`
([frontend.md](frontend.md)); a text assembler is kept for listings.

**Why.** The same language writes the program, computes its configuration
(clock divider, pins, line coder), drives the host side and tests it on the
simulated chip, with the compiler checking registers and labels. A program
is an ordinary function, so parameters (a baud rate, a pin) are function
arguments rather than a macro language.

### D17. Tests through the pads only

**Decision.** Whole-chip tests see only the pads and the SPI protocol, as
the demo board's microcontroller does; the host side is `crates/ferisc-harness`.

**Why.** What passes in simulation then needs no other access on silicon:
the same sequences drive the real chip. Bugs in register decoding, pin
merging or the SPI port cannot hide behind a test backdoor.
