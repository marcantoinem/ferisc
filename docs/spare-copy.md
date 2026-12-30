# A spare copy of a program

Two state machines can run the same program in the same clock cycles, on the
same pins. When one of them stops, in the middle of a bit or anywhere else,
the pins do not show it: the other one was already driving them. The device
at the other end gets the rest of its frame with every edge in the clock
cycle where it was due. The state machine that stopped can be loaded again
while the frame goes on, and come back.

It takes no logic of its own in the chip, only a way to start and feed the
two copies. `crates/ferisc-harness/src/spare/` (Rust) and `host/spare.py` (MicroPython, for the
[demo board](demo-board.md)) do it.

```python
pair = spare.Pair(chip, 0, 1, feeder=2)
pair.load(programs.uart_tx, 8 * 115_200, out=8, set=8, run=[ferisc.SET_PINS_1])
pair.start()
pair.put(b"a long message")
pair.retire(0)       # at any moment: the message goes on without a gap
pair.rejoin()        # loads state machine 0 again, back in step
```

## Why it works

- **They start together.** One write to `CTRL` restarts and enables both
  copies in the same clock cycle. A restart also clears the clock divider and
  its fraction, so their steps fall in the same cycles for good.
- **They stay together.** They see the same input pins and the same IRQ
  flags in the same cycle, so every `wait` and `jmp` goes the same way, clock
  stretching included. A `wait 1 irq` in both consumes the flag once.
- **They need no switch.** Both write the same values to the same pins, so
  the pin merge gives that value, with one copy or two. A stopped state
  machine writes nothing.
- **They get the same words.** A word must reach both TX FIFOs in the same
  cycle, or a copy that waits for it starts before the other. Two ways:

| | State machines | How | For |
| --- | --- | --- | --- |
| Without a feeder | 2 | The host waits until both copies wait for a word (`FDEBUG`), stops them, writes both FIFOs, starts them again in one write | Messages of up to 8 words, with a gap between them |
| With a feeder | 3 | A third state machine runs `pull`, `mov isr, osr`, `push`, and a [FIFO link](host-interface.md#fifo-link) puts each word in both TX FIFOs at once | Streams, frames of any length, and programs that look at the TX FIFO without waiting on it (`ethernet::tx`) |

Each copy fills its own RX FIFO: `get` reads both and compares them.

## Operations

| Rust, Python | What it does |
| --- | --- |
| `load` | Loads and configures both copies, stopped and in step |
| `start` | Starts them in the same cycle |
| `put`, `get` | Sends words to both, receives and compares |
| `in_step` | Compares the FIFO flags of the two in one read of `FSTAT`: a copy that hangs shows there once its FIFOs no longer move |
| `retire` | Stops one copy, at any moment, and takes it off the feeder |
| `rejoin` | Loads the retired copy again while the other runs, then restarts both in one write the next time the program waits for a word |
| `replace` (Rust) | The same with a **new** program: it takes over between two messages, with no pause for loading |

## How it is checked

`crates/ferisc-harness/tests/spare.rs` records the pads at every clock, stops one copy, and
compares them with a run where nothing stops. Main copy and spare are stopped
in turn, at each clock of the message:

| Program | What it adds | Stops tried |
| --- | --- | --- |
| `uart::tx` | retired by the host, reset, hung, loaded with another program | 1,392 |
| `uart::tx` | fractional clock divider | 858 |
| `can::tx` | line coder: stuffing, CRC, acknowledge slot | 2,196 |
| `spi::master` | clock on side-set, data received | 1,792 |
| `i2c::controller` | open drain, acknowledge, a device that stretches the clock | 2,896 |
| `ethernet::tx` | 10 Mbit/s, one step per clock, 16 words through a feeder; every 13th clock | 550 |
| `uart::rx` | receiver: no byte lost | 600 |

No stop changes a single clock of the pads, or a word received. The same
stops applied to both copies do break the frame. Other tests cover a hung
copy that the host finds and retires during a 60-byte message without a gap,
copies that leave and come back six times, a change of program between two
frames, and the two other state machines, which do not notice.

`formal/spare.sby` proves it for **every** program, configuration, input and
clock cycle: from any two states, one common restart puts the two state
machines in the same state; they stay there while they get the same inputs;
and once the main one stops, the pins, directions and IRQ flags get exactly
what the spare gives, whichever has priority on the pins.

`make host-test` runs the Python version on the RTL. It has not run on a
board: there is no chip yet.

## Limits

- It covers a copy that **stops**. A copy that runs wrong still drives the
  pins, and the spare does not outvote it: a program memory written while
  its state machine runs, for example. `retire` first, then load.
- A copy that hangs is still enabled. If its program uses side-set, the
  instruction it hangs on keeps driving the side-set pins until the host
  retires it.
- With a feeder, a hung copy that is not retired blocks the other one once its
  TX FIFO is full, after 8 words: `in_step` is false by then, since the FIFO
  of the hung copy no longer drains like the other's.
- Nothing in the chip retires a hung copy: the host does, after it has looked.
- `rejoin` and `replace` need a moment when the program waits for a word from
  the host. `ethernet::tx` (it polls) and receivers such as `uart::rx` (they
  wait for the line) never do: their pair can only be loaded again whole. The feeder itself has no spare.
- A program that names its own line coder flag (`4 + n`) needs each copy
  built with its own number.
