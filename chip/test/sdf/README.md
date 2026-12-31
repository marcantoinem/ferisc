# Gate-level simulation with SDF delays

The routed netlist of a LibreLane run (`final/nl`) simulated with the delays
that OpenSTA extracted after routing (`final/sdf/<corner>`), at the slow,
typical and fast corners, with Icarus Verilog. Two checks per corner:

1. **cocotb**: the Tiny Tapeout tests of `chip/test/test.py` (the ones the
   `gl_test` job runs at zero delay) on the annotated netlist.
2. **Transaction-level lockstep** (`tb_txn.sv`): the annotated netlist and
   the RTL (`chip/sv/ferisc.sv`, the reference build of `chip/test/lockstep`) under
   the same host traffic.

```
make -C chip/test/sdf CORNER=slow RUN_DIR=runs/wokwi        # one corner
make -C chip/test/sdf all RUN_DIR=runs/wokwi                # slow, typ, fast
make gl-sdf RUN_DIR=runs/wokwi                         # same, from the top
make -C chip/test/sdf CORNER=slow NETLIST=x.nl.v SDF=x.sdf  # explicit files
```

Tools: `iverilog`/`vvp` 12 or later and cocotb (`nix develop .#sim`), the
PDK in `PDK_ROOT` (cell and SRAM Verilog models). Outputs in
`build/<corner>/`: `prep.txt` (what the SDF conversion did),
`txn.log`, `cocotb.log`, `results.xml`.

## Why not the per-cycle lockstep

`chip/test/lockstep` compares every pad on every cycle, which only holds at zero
delay. SCK, CS and the GPIO inputs are asynchronous to `clk`: with real
delays a synchroniser may take an input one cycle earlier or later than the
RTL does, and the chip is still correct. `tb_txn.sv` checks what the host and
the board see instead:

- every bit the host samples on MISO (and on the quad lanes), in every
  transaction, command and dummy phases included, must be identical;
- the sequence of values (deduplicated: the order of the values, not the
  cycle they appear in) of `{uo[3:0], uio_out, uio_oe}` and of `uo[6:4]`
  must be identical;
- each of the 24 output pins must toggle the same number of times;
- no X on the netlist outputs once the traffic starts.

All inputs change 3 ns after an edge of `clk`, never on one. SCK runs at 1,
1/2, 1/3 or 1/5 of the clock frequency, single and quad lane. The traffic:
the random operations of `chip/test/lockstep/tb.sv` (program memory writes, FIFO
writes and reads, configuration, EXEC, CTRL, reads of every register, reads
cut in the middle of a word) with quad lane stretches, then three programs
running together (UART TX on GPIO 8, a sampler of `uio_in` pushing to its RX
FIFO, a driver of GPIO 0-7 from its TX FIFO) fed and drained by the host in
single and quad lane. The per-cycle difference count is printed for
information only.

## What `sdf_prep.py` changes, and why nothing is lost

Icarus cannot take the OpenSTA SDF as it is:

| Problem | Workaround |
| --- | --- |
| `-ginterconnect` makes vvp abort (`NULL handle passed to vpi_scan`) | each non-zero INTERCONNECT becomes an `sdf_ic` delay cell between the net and the one load pin (or top-level output) it times, with the same rise and fall delay |
| `IOPATH A_CLK A_DOUT[i]` (SRAM, per bit) is a syntax error that stops the annotation of the rest of the file | one `IOPATH A_CLK A_DOUT` with the fastest bit, plus an `sdf_ic` cell on each slower bit for the difference |
| escaped names with `.` (`\ferisc_core_0.imem_0...`, clock buffers of the FIFO gates) are mishandled | such instances are renamed, `.`, `[`, `]` becoming `_`, in netlist and SDF alike |
| COND: Icarus cannot select a delay by state; every IOPATH of a pin pair lands on all its paths and the last wins | the IOPATHs of one pin pair are folded into one: the largest of them at slow and typical (pessimistic for setup), the smallest at fast (pessimistic for hold); the same choice within each (min:typ:max) triple |
| `()` (RESET_B -> Q rise) | takes the other value |
| header triples with no typical value, the empty top-level CELL | dropped (Icarus reports them as errors) |
| TIMINGCHECK | dropped and counted: Icarus has no timing checks (so a late signal is caught as a wrong value, not as a violation) |
| the PDK models are in `1ns/10ps` | copies in `build/models` with `1ns/1ps`, nothing else changed; the SRAM model without `FUNCTIONAL` so that it has its specify block |
| Icarus finds each SDF instance by scanning its scope: 100,000 cells in one module take hours | the cells (and the delay cells) are put in groups of 512, each a module whose scalar ports are the nets its cells touch; fill, decap and antenna cells (no function, no timing) are left out |

`sdf_prep.py` stops with an error if any SDF cell has no instance, any
timing arc of a cell model has no delay, or the SDF has an arc the model does
not have. The one documented exception: the SRAM `A_BIST_CLK -> A_DOUT` arc
(BIST port, tied off, not timed by OpenSTA). The Makefile also fails on any
`SDF ERROR` or `SDF WARNING` from vvp.

vvp prints `sorry: multi-bit module path delays ... using the LSB delay for
all bits` at each change of an SRAM output; the Makefile filters it. It is
expected: the model has one 16-bit path, which gets the fastest bit's delay.

## Negative controls

The check must fail when the timing is broken:

```
make CORNER=slow SUFFIX=-100mhz PERIOD_PS=10000 txn          # overspeed
make CORNER=slow SUFFIX=-critx2 PREP_ARGS='--scale <inst>=2 ...' txn
```

The second doubles every cell delay on one critical path (STA, slow corner:
program memory of SM 0 to a FIFO latch, 0 slack with time borrowing).

## Results

See `results.md`.
