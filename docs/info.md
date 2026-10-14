## How it works

Four identical Spade execution units run a fixed instruction ROM. Each unit
drives one of `uo_out[3:0]`. The program raises the output, counts down a long
repeat loop, lowers the output, repeats the delay, and starts again. All four
units share the clock, reset, and ROM contents, so their outputs are synchronized.

`uo_out[7:4]` and `uio_out` are zero. All bidirectional pins remain inputs
(`uio_oe = 0`). The input buses and `ena` do not control the program.

## How to test

Supply a 50 MHz clock on `clk`. Hold `rst_n` low for at least two rising clock
edges, then release it. Reset clears all outputs; the next rising edge raises
`uo_out[3:0]`. Each high/low phase lasts approximately 2^28 clock cycles
(about 5.37 seconds at 50 MHz).

Run `make tt-test` in the development shell to check startup, unused pins, and
reset/restart behavior. The same cocotb testbench supports the hardened netlist
with `GATES=yes make -C test` after copying the `final/nl/*.nl.v` netlist to
`test/gate_level_netlist.v` and setting `PDK_ROOT`.

## External hardware

Observe `uo_out[3:0]` with a logic analyzer, or connect LEDs through suitable
current-limiting resistors on the Tiny Tapeout breakout board.
