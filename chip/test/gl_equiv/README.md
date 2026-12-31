# Netlist against RTL: formal equivalence (`make gl-equiv`)

    make gl-equiv NETLIST=runs/<tag>/final/nl/tt_um_marcantoinem_ferisc.nl.v \
                  LIBERTY=$PDK_ROOT/ihp-sg13cmos5l/libs.ref/sg13cmos5l_stdcell/lib/sg13cmos5l_stdcell_typ_1p20V_25C.lib \
                  RTL_DIR=<the chip/sv/ of that run>

proves that the routed netlist of a hardening run computes the same next
state and the same outputs as `chip/sv/ferisc.sv`, for every state and every
input: not on the cases a simulation happens to run (that is
`make gl-lockstep`), but on all of them. It takes about 8 minutes and
6 GB of memory, with Yosys and Python only (no commercial tool), in
`nix develop .#sim`. It prints `EQUIVALENT` and exits 0, or names the
compare points it could not prove (`chip/build/gl_equiv/status.txt`).

Give it the `ferisc.sv` that was hardened (`RTL_DIR`: a copy of `chip/sv/` with the CI run's `rtl` artifact in it):
Spade numbers its internal nets differently on each build, so the names
of a fresh build do not match an older netlist.

## How

1. Both designs are read into Yosys: the RTL as the flow reads it (with the
   IHP delay cells of `chip/sv/ferisc_ram.sv`), the netlist with each standard
   cell replaced by its function from the liberty file. Hold buffers,
   clock tree buffers, delay cells, tie cells and fillers become wires or
   constants; the latches of the FIFO memories become registers that keep
   their value unless enabled (`latches.v`), the same on both sides.
2. **Key points.** Each register of the RTL is paired with a register of
   the netlist through the RTL names that synthesis kept on the netlist
   (`keypoints.py`; also the registers that synthesis named after a
   neighbouring mux, the output pads by port bit, and, by elimination, a
   register that synthesis renamed, on the same clock and reset as the
   one RTL register left: stored inverted when its reset value is the
   opposite). Each pair is cut:
   its output becomes a free input shared by both designs, and its D,
   enable, clock and reset become outputs to compare. The four SRAM macros
   are cut the same way (their address, data and control pins are
   compared). The clock pins are compared too, so the clock tree and the
   FIFO clock gates are checked.
3. **State machines.** Synthesis re-encodes two small state machines
   one-hot (the host SPI port's phase, 4 states, and the read select, 3).
   The RTL goes through the same Yosys `fsm` pass first, so both designs
   have the same state bits; the one-hot bit of the reset state is the
   register stored inverted.
4. **Proof.** Between the cuts the logic is combinational:
   `equiv_simple` proves each compared output equal in both designs, for
   all values of the cut inputs (SAT). `equiv_induct` would relate any
   register left unpaired; on the real netlist none is left.

A wrong pairing can only make the proof fail, never pass. Only the cut
ports are matched by name (`blacklist.txt` hides every other name), since
an internal name may denote a different net after optimisation.

## Result on a real run

On the layout of 13 December 2026, the netlist of the master CI run
(3f05747, run 49060262964) against its own `ferisc.sv`: 4,447 registers
and latches on each side, all paired (one stored inverted), 6,738 compare
points, **6,738 proven: EQUIVALENT** (9 min 40 s); the same on the layout
signed off on the build machine (v123). Counter-test: the same netlist with
one AND cell of the core changed into an OR fails, on the 4 compare points
it feeds (`A_DIN[6]` of the four program SRAMs). The first run, on the
6 December CI netlist (v88 design), proved 6,482 of 6,482. See
[docs/verification.md](../../../docs/verification.md#netlist-equivalence)
for the current design.

## What it does not show

- Timing: that is static timing analysis.
- The SRAM macro itself (a black box on both sides) and analog effects.
- The FSM re-encoding itself is Yosys's (the same pass on both sides): the
  proof trusts it for those two state machines, 7 bits in all.
