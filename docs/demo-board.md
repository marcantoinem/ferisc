# On the demo board

The RP2350 of the Tiny Tapeout demo board is the host of ferisc. It runs
MicroPython with Tiny Tapeout's SDK, and `firmware/` has what to add to it:

| File | Content |
| --- | --- |
| `firmware/ferisc.py` | The driver: SPI link, registers, program loading, FIFOs |
| `firmware/programs.py` | Programs of the `ferisc` crate as Python, written by the Rust frontend |
| `firmware/spare.py` | A [spare copy](spare-copy.md) of a program on a second state machine |
| `firmware/demo.py` | A first test that needs no wire |
| `firmware/identify.py`, `firmware/listeners.py` | Finds out what an unknown bus is and listens to it ([identify.md](identify.md)) |

None of it has run on a real board yet: there is no chip. `make host-test`
runs these same files against the RTL ([below](#how-it-is-tested)).

## First test

Set the DIP switches of the inputs to off (`ui[0]` to `ui[2]` are the SPI
link), then copy the files with
[mpremote](https://docs.micropython.org/en/latest/reference/mpremote.html):

```sh
mpremote cp firmware/ferisc.py firmware/programs.py firmware/spare.py firmware/demo.py :
mpremote exec "import demo; demo.main()"
```

`demo.main()` selects the project, clocks it at 60 MHz, resets it and reads
`ID`, then writes and reads back random patterns, sends a text from a UART
transmitter to a receiver over `uio[0]` (the pad reads back what the chip
drives), sends pulses at set times on the shared clock and stamps them on
the same pin, and sends the text once more on `uo[0]` at 115,200 baud:

```text
ferisc found, ID 0x4652000C
SPI link: 0 wrong bits
UART loopback on uio[0]: sent b'ferisc', received b'ferisc'
UART with a spare copy, one stopped in the middle: whole
pulses at set times, gaps asked [60, 6000, 100] cycles, measured [60, 6000, 100], late: False
sent b'ferisc' on uo[0] at 115200 baud
PASS
```

## Using the driver

```python
import ferisc, programs

chip = ferisc.connect()
chip.load(0, programs.uart_tx)               # program memory of SM0, read back
chip.setup(0, programs.uart_tx, 8 * 115_200, # 8 steps per bit
           out=8, set=8,                     # TX on GPIO 8 = uo[0]
           run=[ferisc.SET_PINS_1])          # idle level
chip.start(0)
chip.put(0, b"hello")                        # one byte per word
```

- `load(sm, program)` and `setup(sm, program, step_hz, ...)` stop the state
  machine, clear it and empty its FIFOs. `out`, `set`, `side`, `in_` and
  `jmp` are the first GPIO of each pin group ([info.md](info.md#pins) has the
  numbering).
- `start(0, 1)` starts several state machines in the same clock cycle,
  `stop(0, 1)` stops them.
- `put(sm, words)` and `get(sm, count)` watch the FIFO flags, and raise
  `FeriscError` when nothing moves for `timeout_ms`.
- `read(address)`, `write(address, words...)` and `exec(sm, instruction)`
  reach everything else ([host-interface.md](host-interface.md#register-map)).

The SDK keeps the other pins: `tt.uio_in`, `tt.uo_out`, `tt.ui_in[3]` to
`[7]`. Changing `tt.mode` takes the SPI pins back; call `connect()` again.

## The shared clock

```python
import ferisc, programs

chip = ferisc.connect()
full_speed = chip.clk_hz                     # CLKDIV 0: one step a cycle
chip.load(0, programs.pulse_at)
chip.load(1, programs.stamp_edges)
chip.setup(0, programs.pulse_at, full_speed, set=8, run=[ferisc.SET_PINDIRS_1])
chip.setup(1, programs.stamp_edges, full_speed, in_=9)  # the device's answer
chip.start(0, 1)
t = chip.now() + chip.cycles(0.001)          # 1 ms from now
chip.put(0, t)                               # pulse on uo[0] at t
rise, fall = chip.get(1, 2)                  # answer's edges, same clock
print((rise - t) & 0xFFFFFFFF, "cycles")     # its delay + the chip's, fixed
print(chip.late())                           # [] if every time was met
```

- `now()` reads `TIME`, the clock of the four state machines (cycles of the
  60 MHz clock since reset, modulo 2^32); `cycles(seconds)` converts. A time
  can be up to 2^31 cycles ahead (35 s).
- The host only has to queue times early enough: the chip acts on them to
  the cycle however slow the link. A time that is already past when the
  program reaches it is acted on at once, and `late()` lists the state
  machines that missed one (and clears their flags).
- `programs.pins_at` sets pins at a time, `programs.uart_tx_at` starts a
  byte at a time; [programs.md](programs.md#on-the-shared-clock) has the
  list, `demo.clock()` an example with no wire.

## Other programs

`firmware/programs.py` has UART, SPI, I2C, 1-Wire, WS2812, DMX512, NEC,
quadrature and CAN programs, and the four of the shared clock; the comment on each gives its step rate, pins
and word format. To add one, put it in `standard()` in
`software/ferisc/src/micropython/module.rs`, then, in `software/`:

```sh
cargo run -p ferisc --example micropython > ../firmware/programs.py
```

`ferisc::micropython::Module` does the same for programs of your own.

## The SPI link

The PIO of the RP2350 is the SPI master, on its third block (PIO2, state
machine 8). The hardware SPI blocks do not reach these pins. Note that
`machine.SoftSPI` does not work: it reads MISO just after the rising edge of
SCK, when ferisc already sends the next bit.

SCK is 10 MHz unless `connect(sck_hz=...)` says otherwise, and at most half
the clock of ferisc. The limit in practice is the way from SCK to the chip and
from MISO back, through the pads and the multiplexer of Tiny Tapeout. With
the RP2350 at 120 MHz (which the SDK picks for a 60 MHz project), it may take:

| SCK | Time for the round trip |
| --- | --- |
| 10 MHz | 58 ns |
| 15 MHz | 33 ns |
| 20 MHz | 20 ns |
| 30 MHz | 8 ns |

`chip.check_link()` counts wrong bits, to find the limit of a board. The
driver uses one data lane, not the quad mode.

The pins are those of the demo board v3 (RP2350B): SCK GPIO 17, CS 18, MOSI
19, MISO 40, taken from the SDK. The PIO needs all four between GPIO 16 and
47, so the alpha version of that board (SCK on GPIO 12) will not work.

## How it is tested

`make host-test` (cocotb, Icarus) imports the files of `firmware/` unchanged and
runs `demo.main()` on the RTL. MicroPython's own assembler translates the PIO
program, and a model of the PIO (`firmware/test/_rp2.py`) executes it cycle by
cycle on the pads, with the input synchroniser of the RP2350 and a round trip
of 20 ns. Other tests cover SCK from 1 to 15 MHz, the failure at 30 MHz that a
20 ns round trip must cause, full and empty FIFOs, a program longer than a
page, and a spare copy without a feeder.

The model of the PIO and the stand-in for the SDK are ours, written from
their documentation and sources: the first run on a board is still to do.
