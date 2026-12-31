# Unknown buses, identified on the RTL

`firmware/identify.py` is told nothing about the bus on `uio[0]` to `uio[7]`. It
has the chip listen, guesses what the bus is, loads the listener of that
protocol and checks it on the live traffic
([docs/identify.md](../../../docs/identify.md)). Here the bus is simulated and
the chip is the RTL (`chip/sv/ferisc.sv`, Verilator).

```sh
nix develop .#sim -c make identify-test          # from the root: a small draw
python3 draw.py <seed> 200 40                    # a draw of your own
python3 trial.py <seed>/<number> <class name>    # one bus of it, with a log
```

| File | Content |
| --- | --- |
| `buses.py` | The traffic: 8 protocols that `identify.py` knows, 11 kinds of signal that it does not |
| `test_buses.py` | sigrok reads the 8 protocols, so that they are the real ones |
| `trial.py` | One bus, and the judge of the answer |
| `draw.py` | Many buses drawn from a seed, and the table |
| `sim.py`, `server.cpp` | The simulated chip and its SPI link, under the unchanged `firmware/ferisc.py` |

## The sealed draw

Rules, fixed before the draw:

- **Code**: `firmware/`, `firmware/test/identify/` and the RTL as in the commit that adds
  this file. Nothing in them changes between that commit and the draw.
- **Seed**: the full SHA-1 of the first commit on the default branch of
  [NixOS/nixpkgs](https://github.com/NixOS/nixpkgs) whose committer date is
  at or after **2026-12-30T06:00:00Z**, as listed by GitHub's commit search
  (`repo:NixOS/nixpkgs committer-date:>=2026-12-30T06:00:00Z`, sorted by committer date,
  ascending; on a tie, the smallest SHA). This file is pushed before that
  time, so nobody could know the seed when the code was frozen.
- **Draw**: `python3 draw.py <seed> 200 40`, run once: 200 buses of the
  known protocols and 40 signals of other kinds. The kind, the rate, the
  pins, the frame format, the clock error, the pauses and the data all come
  from the seed. If the machine stops, the same command runs again: the
  same seed gives the same buses and the same answers.
- **Right** means: the protocol, the role of every pin, the rate within 3 %,
  the frame format or the SPI mode, and data received that is exactly a part
  of what was sent, with no hole; and the chip never drove a pin. For the 40
  others, right means that nothing was found. Two things cannot be told
  from outside and are not asked for: which SPI data line is MOSI, and
  whether a UART sends one stop bit or two. A crash counts as wrong.
- `identify.py` was written without `Dht22`, `Sent` and `Jtag`, and not
  changed for them since.
- **All results are published** in [RESULTS.md](RESULTS.md), the wrong ones
  included.
