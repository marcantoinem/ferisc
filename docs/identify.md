# Identifying an unknown bus

Connect a bus nobody described to `uio[0]` to `uio[7]`, in any order. The
chip listens, the host works out what the bus is, and the chip is
reprogrammed as a listener of that protocol. No RTL was added for this: it
is host software (`firmware/identify.py`) and twenty small programs.

```python
import ferisc, identify

chip = ferisc.connect()
for bus in identify.identify(chip):
    print(bus)         # I2C 400000 Hz, SDA = uio[5], SCL = uio[2]: 40 bytes, 10 of 10 addresses acknowledged
    print(bus.items)   # the bytes received meanwhile
```

Copy `firmware/ferisc.py`, `firmware/listeners.py` and `firmware/identify.py` to the
demo board ([demo-board.md](demo-board.md)); `identify(chip, log=print)`
shows each step. None of this has run on a real board yet.

ferisc only listens: none of the programs drives a pin, so an unknown bus
is not disturbed.

## How it works

1. **Record.** State machine 0 runs a recorder and the three others pass its
   words along, which makes a queue of 56 words. The host port is too slow to
   follow every pin at every clock, so nothing is sampled: `listen::changes`
   gives the levels of the eight pins each time one moves, and
   `pulse::levels` the length of each level of one pin.
2. **Guess.** Several lines are told apart by the order in which they move:
   data that changes only while a clock is low, eight clocks per chip
   select, a pair in opposition. One line is told by its lengths: a 9 ms
   leader, a 480 µs reset, or a bit time that divides every low. Each
   possible role of each pin gets a score.
3. **Check on live traffic.** The best guess is loaded with the rate found
   and must read the bus: a wrong one is dropped for the next. If none is
   left, the answer is "nothing".
4. **Keep listening.** The listener that passed stays loaded and running;
   `bus.listener.more(chip)` returns what comes next.

| Protocol | Range | What settles it |
| --- | --- | --- |
| UART | 7E1, 7O1, 8N1, 8E1, 8O1, 9N1, 2,400 baud to 3 Mbaud | 40 frames whose stop bit is right, and parity when there is one |
| I2C | up to 1 MHz | whole bytes between START and STOP, addresses acknowledged |
| SPI | modes 0 to 3, up to 4 MHz, one or two data lines, with chip select | whole bytes in every transfer |
| CAN | 2.0 A and B, up to 1 Mbit/s | CRC-15 of at least 3 frames |
| 1-Wire | standard speed | reset, presence, a known command, CRC-8 of serial numbers |
| PS/2 | 10 to 16.7 kHz | start, odd parity and stop bits |
| NEC infrared | demodulated, active low | the command and its inverse |
| USB low speed | D- and D+ on neighbouring pins | PID and its complement, CRC-5, CRC-16 |

The programs are in `software/ferisc/src/programs/listen.rs`, with a few of
the [catalog](programs.md); `firmware/listeners.py` is written by
`cargo run -p ferisc --example micropython listeners` in `software/`.

## How often it is right

On the RTL, against random buses: the kind, the pins, the rate, the format,
the clock error and the data are drawn from a seed. The code and the rules
were pushed before the seed existed
([rules](../firmware/test/identify/README.md), [results](../firmware/test/identify/RESULTS.md)).

| | Drawn | Right |
| --- | --- | --- |
| Buses of the eight protocols | 200 | **199** |
| Other signals, to be refused (PWM, servo, Manchester, WS2812, SIRC, quadrature, I2S, noise, DHT22, SENT, JTAG) | 40 | **40** |

Right means the protocol, every pin, the rate, the format and all the data
received. The one miss is an I2C bus whose first byte was marked wrongly,
because listening began in the middle of a transaction; this was corrected
after the draw. Another draw later showed a PWM signal taken for a UART;
that is corrected too. The search takes 0.05 to 0.1 s of bus time in general, 0.4 s
for PS/2 and 0.7 s for NEC.

## Limits

- Everything above is simulation. A real bus also has ringing, noise and
  levels of its own.
- The bus has to talk: with no traffic there is nothing to identify.
- From outside, MOSI and MISO look the same (they are called data A and
  data B), and so do one and two stop bits. SPI without a chip select is not
  recognised.
- UART and SPI carry no CRC. Without parity, a UART is accepted on its stop
  bits alone, which is the weakest check of the eight.
- A UART with a parity bit whose every value looks alike is reported as 8 or
  9 data bits.
- Not covered: inverted UART, 7N1, 1-Wire overdrive, CAN FD data phase, USB
  full speed, and the other protocols of the catalog, which give "nothing".
- A pair of UART lines is reported as two buses, but the draw only has
  single ones.
