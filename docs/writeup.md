# ferisc: write-up

This is the write-up of ferisc for the
[Jane Street protocol emulator ASIC competition](https://blog.janestreet.com/protocol-emulator-asic-competition/).
It tells the story of the design in one read: what the chip is, why it can
learn protocols it was not designed for, what is new in it, how it is
verified, how it was laid out, and how AI tools were used to build it. The
reference pages it links to hold the details.

Contents: [In one paragraph](#in-one-paragraph) ·
[Flexibility](#flexibility-protocols-after-fabrication) ·
[Architecture](#architecture-in-brief) ·
[Techniques](#techniques-worth-explaining) ·
[Verification](#verification-approach) ·
[Physical design](#physical-design) ·
[Toolchain](#toolchain) ·
[Limits](#limits-and-what-comes-next) ·
[Use of AI](#use-of-ai)

## In one paragraph

ferisc is a programmable protocol engine on an 8x4 Tiny Tapeout tile of
the IHP SG13CMOS5L process, at 60 MHz. Four small state machines, each with
its own 256-word program SRAM, run programs that a host loads over SPI and
drive 16 GPIOs with cycle-exact timing. The programming model is the RP2040
PIO's, extended where real protocols needed it: a line coder per state
machine (bit stuffing, NRZI, Manchester, a CRC of any polynomial up to 32
bits, clock recovery), a fractional clock divider, bounded waits, FIFO
links between state machines, and a host port clocked by the host's own
SCK that reaches 240 Mbit/s in quad mode. There is no protocol logic on the
chip: the 108 programs of [programs.md](programs.md), for 126 protocols, from UART to CAN FD,
FlexRay, USB full speed and 10BASE-T, are Rust functions, each tested on the
whole simulated chip through its pads. Sixteen protocols were drawn at random
from sealed lists after the RTL freeze, in two rounds, and sigrok read all sixteen exactly. The layout signs off with DRC, LVS,
antenna, timing at three corners, the IR-drop report and the Tiny Tapeout
precheck all clean.

## Flexibility: protocols after fabrication

The judging puts flexibility first: can the chip be reprogrammed for
protocols it was not designed for? ferisc answers this with its own history.

**About 50 protocols were written after the RTL was frozen.** Commit
`12dde04` (12 December 2026) closed the feature set, and the RTL did not
change for 18 days. In that time, without touching a line of hardware, we added USB full
speed, SAE J1850 VPW, ISO 7816-3 smart cards, FlexRay at 10 Mbit/s, SD
cards on the SD bus and in SPI mode, CAN FD with frames up to 64 bytes and
its CRC-17 and CRC-21, then 25 more (SpaceWire, ARINC 429, PROFIBUS DP,
IO-Link, M-Bus, DCF77, Qi, game pads, RFID...), and last 9 chosen because
sigrok has a decoder for them (Sega Maple Bus, AC'97, Commodore IEC, ISO
14443-A, Renesas AUD, PT2262 and EV1527 encoders, ST7735 displays, DSI,
stepper STEP/DIR). This is exactly the
situation the competition describes: protocols that a user of the
fabricated chip brings later. Each is a program plus, where needed, a
configuration of the line coder, and each passes its whole-chip test.
One change to the RTL came after (30 December, commit `1832a9b`): the
shared clock below. It only adds a counter, two instruction encodings that
were reserved and four flag bits; every program, test and proof passed
again on it unchanged, and the layout was signed off again.

**Time as a resource: the shared clock.** The four state machines read one
32-bit clock of system clock cycles. `isr = time` stamps an event to the
cycle; `wait(deadline())` acts in the very cycle the clock reaches a time
the host gave, however slow the host link was; a deadline met late raises a
flag for that state machine (`FDEBUG[4 + sm]`), so a missed time never goes
unnoticed. Four library programs put it to use
([programs.md](programs.md#on-the-shared-clock)): timestamps of every edge
(a logic analyser that sends times, not samples), a pulse at a set time,
pins set on a schedule, a UART byte that starts at a set time. A stimulus on
one state machine and its answer stamped on another give a device's delay
to 16.7 ns. A proof (`deadline.sby`) shows that such a wait is never early
and that a late one always raises the flag.

**Protocols nobody chose.** We picked those ourselves, so we also ran a
held-out round ([heldout/](../heldout/README.md)). A pool of 24 protocols
that ferisc had no program for, each with a sigrok decoder, was committed
with its hash and the draw script before the seed existed; the seed was the
first nixpkgs commit after a fixed time. The 8 drawn protocols (PJDL, AVR
PDI, TI SDQ, SDA 2506 EEPROM, EM4305 and T55x7 RFID downlinks, a Gray-code
encoder, a digital caliper) were written in about half an hour for the
frozen chip, and sigrok read all 8 exactly
([results](../heldout/RESULTS.md)). A second round six days later, with a
new pool (DS28EA00, AVR ISP, 24xx EEPROM, SIPI over LFAST, STM32 JTAG,
X2444M, Z80 bus, 93xx EEPROM drawn), also gave 8 of 8
([results](../heldout/round2/RESULTS.md)). A third round tested the
documentation instead of us: 18 protocols drawn from a sealed pool of 36
were written by six fresh AI agents that had the documentation and the
frontend but neither the RTL nor a simulator, and judged by sigrok or
device models sealed before they started. 13 of 18 passed on the first
run; three judge errors were found and corrected (two of them had refused a
correct program), so 14 of 18 were right as handed in, and the other four passed
after one correction each ([results](../heldout/round3/RESULTS.md)).

**The hardware is generic on purpose.** The only protocol-shaped hardware is
the line coder, and nothing in it names a protocol: the stuffing rule
(equal levels for CAN, ones for USB and HDLC), the run length, NRZI,
Manchester, the bit period and the CRC polynomial are register fields. The
CRC register takes any polynomial of 1 to 32 bits, and a formal proof shows
the hardware computes the textbook CRC for every one of them. A CRC that
nobody had in mind when the chip was designed (CRC-24 for FlexRay, CRC-17
and CRC-21 for CAN FD) is a register write.

**What a new protocol costs a user.** A program is a Rust function; its
parameters (bit rate, pins, polarity) are ordinary arguments, and the
frontend computes the clock divider and the configuration words. A UART
transmitter is six instructions:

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

The host loads the words over SPI, writes a few configuration registers and
starts the state machine; [getting-started.md](getting-started.md) walks
through it. Because the encoding follows the RP2040 PIO, the existing body
of PIO programs translates mostly line by line
([architecture.md](architecture.md#compared-with-the-rp2040-pio)).

**How far the instruction set goes.** The catalog in
[programs.md](programs.md) groups 108 programs for 126 protocols and device
families into serial links and fieldbuses, synchronous buses, line-coded
links, single-wire and pulse-coded devices, audio and time codes, infrared,
debug probes (JTAG, SWD), displays, sensors and motion. Its
[patterns](programs.md#patterns) section shows the tricks that cover
protocols without new hardware: open drain through pin directions, words
that carry their own framing flags, half duplex on one state machine,
several state machines on one bus signalling through IRQ flags.

**A bus nobody described.** Reprogramming also works on a live unknown
bus. The chip first runs recorders on the eight `uio` pins; the host
guesses the protocol, the pins and the rate from what they saw, loads the
listener of that protocol, and accepts it only if the CRC, the parity or
the acknowledges of the live traffic agree. On a sealed random draw, 199 of 200
buses of eight protocols were identified, with their pins, rate and data,
and 40 of 40 signals of other kinds were refused
([how it works](identify.md)). All of this is software written after the
RTL freeze, and simulated only.

## Architecture in brief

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

| Part | In short | Reference |
| --- | --- | --- |
| State machine | eight PIO-like instructions (`jmp`, `wait`, `in`, `out`, `push`/`pull`, `mov`, `irq`, `set`), side-set and delay on every instruction, one step every `CLKDIV` clocks | [isa.md](isa.md) |
| Program memory | one IHP 256x16 SRAM per state machine, so each runs one instruction per cycle and holds several programs | [decisions.md](decisions.md#d9-program-memory-in-sram-macros-one-per-state-machine) |
| FIFOs | 8 words of 32 bits each way, in latches | [decisions.md](decisions.md#d10-fifos-in-latches-8-words-everywhere) |
| Line coder | stuffing, NRZI, Manchester, any CRC up to 32 bits, resync | [line-coder.md](line-coder.md) |
| Clock divider | 16.8 fractional: 115,200 baud, I2S at 48 kHz and WS2812 within tens of ppm | [decisions.md](decisions.md#d5-a-fractional-clock-divider) |
| Waits and IRQs | `wait` can time out, `jmp pin` can test and clear an IRQ flag | [decisions.md](decisions.md#d6-bounded-waits-and-irq-jumps) |
| FIFO link | an RX FIFO can feed another state machine's TX FIFO without the host | [host-interface.md](host-interface.md#fifo-link) |
| Host port | SPI clocked by SCK, single or quad lane, up to the system clock | [host-interface.md](host-interface.md) |

The clock is 60 MHz because 10BASE-T's Manchester half bit is then exactly
3 cycles and a USB full-speed bit exactly 5; at 50 MHz neither is possible
([D2](decisions.md#d2-60-mhz-system-clock)). Every choice of this kind is
recorded with its reason, its evidence and what was tried instead in
[decisions.md](decisions.md).

## Techniques worth explaining

### A line coder that knows no protocol

CAN, USB, HDLC and Ethernet need per-bit work: insert a stuff bit after
five equal bits, flip the line on zeros, split a bit into two halves,
update a CRC. In software that costs several instructions per bit, which a
12 Mbit/s USB bit (5 cycles) or a 10BASE-T half bit (3 cycles) does not
leave. ferisc puts this work in a small block between each state machine's
shift registers and its pins, and makes every rule a field. The program
still decides the frame: it writes the bits and tells the coder when the CRC
starts and ends. The result is that a 10BASE-T node fits in two state
machines at full speed ([line-coder.md](line-coder.md#example-10base-t)), and
FlexRay and CAN FD arrived later with no hardware change.

### A host port clocked by the host

Most SPI peripherals sample SCK with the system clock, which limits SCK to
a quarter or a sixth of it. ferisc's shift register is clocked by SCK
itself; only three toggles and held data cross to the system clock through
synchronisers. The host can then run SCK up to 60 MHz: 60 Mbit/s on one
lane, 240 Mbit/s in quad mode, which streaming Ethernet needs. Static timing
checks the SCK domain separately, and a test runs the port at every SCK
from clk to clk/7, both phases, single and quad
([D7](decisions.md#d7-the-spi-port-runs-on-the-hosts-clock)).

### FIFOs in latches without hold races

Latches are half the size of flops, but a latch RAM has a classic hazard:
the master latch that holds the written data can change while a word latch
is closing. ferisc uses two master banks chosen by the parity of the write
pointer. Consecutive writes go to words of opposite parity, so the bank a
closing word reads is stable for a whole cycle: the race disappears by
construction, and a formal proof carries the invariant that guarantees it
([D11](decisions.md#d11-even-and-odd-master-latch-banks)). This also cut the
slew violations from over 300 to 2, because no single latch drives the
whole array any more.

### Timing contracts checked on every path

A protocol program is only right if its timing is: a branch one step
longer than its twin shifts every following bit. Simulation sees the paths
the test takes; `Timing::from_program` walks every path of a compiled
program without running it and returns the step counts between pin events.
Each protocol program has a contract: a formula of its parameters (UART bit
time and sample point, I2C quarters, Manchester half bits...) checked for
every parameter value the program accepts (7,915 sets), or the exact set of
intervals. The contract is written in the program's own
`#[program(timing(..))]`, and the macro checks it while compiling, for the
parameter values the program accepts: a late program is a compile error at
the late statement (105 of the 108 programs; every build checks the other 3
and any other values). The same walk is the loader's gate: `Contract::certify`
refuses a program whose paths break its contract and names the path, and
`load_certified` writes only accepted programs. A formal proof
(`timing.sby`) shows that the chip runs any program at exactly the step
counts the walk adds up, and holds an instruction back only at a `wait`,
the line coder's bit clock, or a FIFO, which raises a stall flag. So a
program the loader accepts never moves a pin early or late while that flag
stays clear ([programs.md](programs.md#timing-contracts)).

### A spare copy that takes over without a gap

Two state machines can run one program in the same clock cycles on the same
pins: one `CTRL` write restarts both, clock dividers included, and a FIFO
link gives both each word in the same cycle. When one stops in the middle of
a bit, the pads do not change by a single clock, because the other was
already driving them: no detection and no switch. The one that stopped is
loaded again, or with a new program, while the frame goes on. This came
after the RTL freeze and needed no change to the chip. It is tested by
stopping each copy at every clock of UART, CAN, SPI and I2C messages, and
proved for every program ([spare-copy.md](spare-copy.md)). It covers a copy
that stops, not one that drives wrong levels.

### Programs as Rust functions

Programs are written with `#[ferisc::program]`, a procedural macro in the
style of GPU kernel languages: registers and instructions run on the chip,
everything else (loops over parameters, constants, configuration) runs at
build time. The same language writes the program, computes its
configuration, drives the host side and tests it, with the compiler
checking registers and labels; a program that can never fit is a compile
error. A text assembler is kept for listings and checked bit for bit
against the frontend ([frontend.md](frontend.md)).

## Verification approach

The principle is that no claim rests on a single kind of evidence written by
the same hand as the design. [verification.md](verification.md) has the
full table; the outline:

| Layer | What it shows | How |
| --- | --- | --- |
| Whole-chip tests | instructions, registers, FIFOs and every protocol program work | 448 Rust tests, most of them on the Verilated RTL, through the pads and the SPI port only, as the demo board's microcontroller sees the chip |
| Device and bus models | each program talks to a real counterpart | models of a DS18B20, a JTAG TAP, an SWD port, a PS/2 keyboard, a quad SPI flash...; error cases (corrupted CAN bits, a receiver 3 % slow, an absent device) |
| Independent decoders | an outside implementation agrees | sigrok's decoders read the recorded pads at the real bit rate: 78 of the 108 programs, every one sigrok has a working decoder for; the measuring programs (pulse widths, sensing, a logic analyser, SSI, a Manchester reader) agree with sigrok's own measurements of their pins (11 more); Wireshark and community sigrok decoders at pinned commits read 17 more (Ethernet, DShot, DCC, SENT, PPM, MIL-STD-1553, Joybus, HDLC, ISO 7816, ARINC 429, HX711, QSPI, PS/2 host, PDM): 106 of 108; they share no code with ferisc |
| Held-out and blind rounds | it works on protocols and frames nobody chose | two rounds of 8 protocols drawn from sealed pools, 8 of 8 read by sigrok each time; a third round of 18 written by AI agents from the docs alone, 14 of 18 right as handed in, 18 of 18 after one correction each; random frames from a seed given at run time on 12 protocols |
| Timing contracts | the timing holds on every path, not just the tested one, and a program that breaks it does not compile and is never loaded | static analysis of every path, in the `#[program]` macro at compile time for the parameter values each program accepts, again at every build, and in the host loader, which refuses any program outside its contract |
| Formal proofs | every block against its document: the whole instruction set, the line coder, the FIFOs (flop and latch), the CRC for every polynomial of 1 to 32 bits, the fractional divider, the program memory path, the host port and its clock crossing, the pins; and that no edge of any program is late without the chip flagging it | 18 SymbiYosys proofs on the generated Verilog that is hardened (17 unbounded, the clock crossing bounded), against reference models written separately |
| Mutation testing | the tests would notice a bug | 149 mutants of the final RTL: 147 killed by the whole suite, the 2 others shown equivalent (an earlier draw: 138 of 148, 10 equivalent) |
| Netlist equivalence | the routed netlist computes what the RTL does | formal key-point equivalence on the reference layout's netlist: 6,802 of 6,802 points |
| Lockstep | the latch memories behave like flop memories; the netlist agrees in simulation too | random host traffic, every output compared every cycle; gate level: 8 seeds, 1,538,232 cycles, 0 mismatch |
| Delay simulation | the final netlist works with its real delays at every corner | SDF of the slow, typical and fast corners at 60 MHz: cocotb and a transaction-level lockstep against the RTL, 0 mismatch at each corner; the slow corner at 100 MHz and a critical path at twice its delay fail, as they should |
| Signoff | the layout is manufacturable and meets timing | DRC, LVS, antenna, STA at 3 corners, IR drop, Tiny Tapeout precheck, cocotb on the netlist |

Two points deserve a sentence each. Testing only through the pads means a
passing test needs no hidden access on silicon: the same SPI sequences
drive the real chip. And the mutation run was useful beyond its score: the
first pass killed 83 % of the mutants, the survivors pointed at four real
gaps in the tests, and closing them raised it to 93 %. A new draw on the
final RTL, with the shared clock, found no gap: 147 of 149 killed.

Every line of that table can be rerun with one command: `make replay`
checks the held-out draw against its sealed hashes, reruns the tests, the
held-out and blind rounds under sigrok, the contracts and the proofs, and
prints what it measured (about 7 minutes; `RUN_DIR=` adds the delay
simulation of a layout run).

What is not verified is listed just as plainly in
[verification.md](verification.md#what-is-not-verified): there is no
silicon yet, the delay simulation cannot check setup and hold times
(Icarus ignores them; static timing analysis covers them), each block is proved on its own rather than the whole chip in
one proof, the host clock crossing is proved for a bounded number of
cycles, and the device models other than sigrok were written by us.

## Physical design

The signed-off numbers are in [physical-design.md](physical-design.md): die
1,724 x 711 µm, 64 % utilisation, four SRAM macros along the bottom edge,
setup clean at every corner (+1.07 ns worst at the slow corner), hold
+0.288 ns at the fast corner, IR drop 0.46 mV worst, precheck passed. It
signs off under LibreLane 3.1.0.dev4 (the CI) and under 3.1.0 (the
action's default since 23 December). The
layout is built by Tiny Tapeout's own GitHub action on CI; about 130 full
LibreLane runs on a local server explored the settings first.

Three problems shaped the flow and may help other entrants:

- **Routing near the cliff.** The final feature set first landed at 65 %
  utilisation and did not route. Removing a redundant CRC register, making
  the FIFO clock gates an explicit AND cell (clock tree synthesis had cloned
  64 inverters into 2,048) and AREA 0 synthesis brought it back to 64 % with
  no feature removed ([D4](decisions.md#d4-one-crc-polynomial-register-per-state-machine),
  [D12](decisions.md#d12-an-explicit-clock-gate-cell-for-the-fifo-words),
  [D15](decisions.md#d15-area-0-synthesis)).
- **Hold margin where it is lost.** After routing, the SRAM clocks and the
  FIFO latch banks arrive later than estimated. A global hold margin padded
  every short path until routing failed; targeted margins on those few
  hundred paths closed hold without it
  ([D13](decisions.md#d13-targeted-hold-margins-rather-than-a-global-one)).
- **A false short at the SRAM.** From LibreLane 3.1.0.dev6, the power grid
  check reads a Metal4 obstruction in the SRAM's LEF as metal and reports a
  short that is not in the GDS. We measured it (same layout: dev4 finds all
  shapes connected, dev8 reports 32 shorts, and the SRAM GDS has no Metal4
  there), reported it, and Tiny Tapeout confirmed the false positive and
  recommended dev4 for SRAM designs. CI pins that version with the IR-drop
  report on ([D14](decisions.md#d14-librelane-310dev4-with-the-ir-drop-report-on)).

One more lesson: the Spade compiler numbers internal instances in the order
its threads ask for them, so each build of the same sources gave a slightly
different netlist, and each CI run another layout. One run had clock tree
synthesis leave a FIFO clock gate input unconnected. The SDC now carries a
structural guard that reconnects any such orphan gate after clock tree
synthesis and does nothing otherwise; it was validated on the very state that
failed. The `Makefile` now runs the Spade compiler on one thread, and hands it
its source files sorted (`chip/spadec-sorted`), since swim passes them in the
order the file system lists them, which differed between our two CI runners.
The same commit now gives the same Verilog byte for byte on any machine. The CI builds
`chip/sv/ferisc.sv` once per run, and layout and gate-level test take that file.

## Toolchain

| Need | What ferisc provides |
| --- | --- |
| RTL | Spade (`chip/src/`), compiled to `chip/sv/ferisc.sv`; a SystemVerilog wrapper for the SRAM and latch RAM |
| Programs | the Rust frontend `#[ferisc::program]` and 108 ready programs in `software/ferisc/src/programs/`; a text assembler |
| Host side | `ferisc::config` computes divider and configuration words; `chip/harness` is a reference host that speaks the SPI protocol; `firmware/` is the MicroPython driver for the demo board ([demo-board.md](demo-board.md)) |
| Simulation | `make test` (Verilator through Marlin), `make tt-test` (cocotb), `make tt-lockstep`, `make gl-lockstep`, `make gl-sdf` (3 corners) |
| Proofs | `make formal` (18 SymbiYosys proofs), `make gl-equiv`, `chip/formal/mutate.py` |
| Replay | `make replay`: every claim of the documentation, one line of result each |
| Layout | `make gds` locally, the Tiny Tapeout action in CI |
| FPGA | the same core on a PYNQ-Z2 (`make bitstream`) |

[getting-started.md](getting-started.md) goes from a fresh clone to a first
program on the simulated chip.

## Limits and what comes next

- No silicon, and a first FPGA bench only: the chip runs on a PYNQ-Z2 at
  62.5 MHz, and a self-test of one state machine (a program that switches
  LED patterns) passed there
  ([fpga-testing.md](fpga-testing.md)); the protocols have not met real
  devices yet. The first thing to do with a chip is to replay the whole-chip
  test sequences from the demo board's RP2350, since they only use the pads.
- 16 GPIOs and 4 state machines bound what runs at once: a 10BASE-T node
  takes two state machines, a CAN FD node with its CRC checkers four.
- The proofs cover each block against its document; the chip as one piece
  rests on the whole-chip tests, and the host clock crossing is proved for a
  bounded number of cycles.
- The chip does not refuse a late program by itself: the checks run in the
  compiler and the host's loader. On chip, only a wait for a deadline knows
  it is late (it raises a flag); a guard that stops a state machine before
  any edge outside its contract would need more RTL.
- 2 of the 108 programs (`quadrature::counter`, `biss::read`) have no
  outside decoder to check them against, only our own models.
- The host port at high SCK is limited by pads and board delay, which the
  host should calibrate ([host-interface.md](host-interface.md#timing-of-the-port)).

## Use of AI

ferisc was built with Claude (Anthropic) through Claude Code: it wrote most
of the RTL changes, the programs, the tests, the proofs and the
documentation, and ran the layout runs on our server, while we set the
direction and made the decisions. No result rests on its say-so: the
strongest claims come from tools it did not write. The full account, with
the cases where it was wrong and what caught them, is in
[ai-statement.md](ai-statement.md).
