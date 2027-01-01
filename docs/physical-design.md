# Physical design

ferisc is built for the IHP **SG13CMOS5L** process (130 nm, 1.2 V core)
on an **8x4 Tiny Tapeout tile**, at a
**60 MHz** system clock. This page gives the signed-off numbers, the
floorplan, why the flow settings differ from the defaults, and how to
rebuild the layout. The settings live in `src/config.json` and the
constraints in `chip/layout/ferisc_pnr.sdc`. The SDC explains each of its parts
in comments; the commit that introduced a setting gives the measurements
behind it (`git log -S'"SETTING"' -- src/config.json`).

Contents: [At a glance](#at-a-glance) ·
[Floorplan](#floorplan) · [Timing](#timing) · [Power](#power) ·
[Flow settings](#flow-settings) · [Magic DRC](#magic-drc) ·
[Building the layout](#building-the-layout)

## At a glance

Results of the reference build: the CI path of the `gds` job (Tiny Tapeout
action, `tt_tool.py --harden`, LibreLane 3.1.0.dev4, PDK `89d42ee`).

They are for `ferisc.sv` as it was before `sm.spade` and `core.spade` were
split into modules. The file generated since then has the same logic under other
names, so hardening it gives another layout, not built yet.

| | Value |
| --- | --- |
| Die | 1,724.16 x 710.64 µm (8x4 tiles), core 1,208,170 µm² |
| Synthesis | 30,845 cells, 422,772 µm² (`SYNTH_STRATEGY` AREA 0) |
| After place and route | 45,751 standard cells (659,404 µm²) and 4 SRAM macros (112,508 µm²) |
| Core utilisation | 63.9 % (60.2 % without the SRAMs) |
| Hold buffers | 6,521 (106,353 µm², 8.8 % of the core) |
| Clock tree | 1,075 buffers, 140 inverters |
| Wire length, vias | 2.67 m, 318,719 vias |
| Setup | no violation at any corner (worst path not ending on a latch, slow corner: +1.07 ns) |
| Hold | +0.288 / +0.581 / +1.062 ns at the fast / typical / slow corner |
| Max slew, max capacitance | 0, 0 |
| Power (default activity) | 15.1 mW typical, 18.9 mW fast, 12.0 mW slow |
| IR drop (typical) | VPWR 0.46 mV worst (0.04 %), VGND 0.45 mV, all shapes connected |
| Signoff | detailed routing 0 violations, KLayout DRC 0, LVS clean, antenna 0; Magic DRC: 123,743 markers, all inside the 4 SRAM macros (IHP's macro, none in our routing) |
| Tiny Tapeout precheck | 10/10 (tt-support-tools main c32fff6), with the build's PDK and with `e73adb4` |
| Gate-level checks | cocotb 2/2; lockstep 8 seeds, 1,538,232 cycles, 0 mismatch; netlist = RTL (6,802 of 6,802 proven); SDF simulation at the slow, typical and fast corners, 2 seeds each, 0 mismatch |
| Flow time | 116 minutes on 11 threads (beside two other flows) |

Tool versions in that build: OpenROAD `dcf36133`, Yosys 0.69, Magic 8.3.677,
KLayout 0.30.12, Netgen 1.5.323. GDS md5 `bf5ecd2df37f260e27d040deeae1a089` (a GDS holds its write date, so each rebuild has another md5; with the date fields zeroed, every rebuild of this layout gives `9898d186ab392ffcc8bf6110d162142f`).

The timing repair after global routing in LibreLane 3.1.0.dev4 gives one of two layouts from run to run (one hold cell mirrored), whatever the thread count: this one, and a second that signs off the same way (setup +1.06 ns, hold +0.227 ns at the fast corner, 45,765 cells, Magic 123,743 markers all inside the SRAMs, precheck, lockstep, SDF and netlist = RTL passed). So the CI can give either.

## Floorplan

![Floorplan: the four SRAMs along the bottom edge, one state machine per
quadrant, the FIFO link in the centre and the host port at the top
centre](images/floorplan.png)

The four program memories (`RM_IHPSG13_1P_256x16_c2_bm_bist`, one per
state machine) are placed by hand along the bottom edge (`MACROS` in
`src/config.json`), 472 µm apart. Everything else is placed by the tool,
and settles as shown: one state machine per quadrant (SM0 top left, SM1
bottom left, SM2 bottom right, SM3 top right), each next to its own SRAM;
the transmit FIFOs on the left and right edges; the FIFO link, which joins
the receive FIFOs to the host write bus, in the middle; the host SPI port
and global control at the top centre, between the pads it serves.

The picture is drawn from the routed design: each 30 µm square takes the
colour of the block that owns most of its cells.

The power grid is the Tiny Tapeout one: vertical Metal4 stripes every
67.44 µm. Over the SRAMs, LibreLane's power grid step is replaced by
`Project.ExtendPowerStripes` (`librelane_plugin_sram_pdn.py`,
`chip/layout/odb_stripes.py`), taken unchanged from the
[Tiny Tapeout SRAM example](https://github.com/TinyTapeout/ttihp-cmos5l-sram-example):
it extends the stripes across the macros and connects them to the SRAM's
`VDD!`, `VDDARRAY!` and `VSS!` rails.

## Timing

One 60 MHz clock (`clk`, 16.667 ns) runs the whole design, except the host
SPI port: its shift registers run on SCK, constrained as a second clock as
fast as the system clock and unrelated to it. Every crossing between the
two goes through a two-flop toggle synchroniser or through data held still
while the other side reads it, so no path between them is timed. The
FIFOs and the four FIFO master latch banks use latches on gated clocks;
the program memories are SRAM macros.

Worst slack per kind of path at the reference build:

| Path | Fast | Typical | Slow |
| --- | --- | --- | --- |
| Setup, flop to flop | +10.60 ns | +7.61 ns | +2.48 ns |
| Setup, FIFO clock gates | +6.58 ns | +5.91 ns | +1.51 ns |
| Setup, SRAM output to flop | +10.25 ns | +6.95 ns | +1.07 ns |
| Setup, into the SRAMs | +10.41 ns | +7.39 ns | +2.20 ns |
| Setup, all paths | +2.51 ns | met¹ | met¹ |
| Hold, flop to FIFO master latch | **+0.288 ns** | +0.619 ns | +1.207 ns |
| Hold, FIFO word latch to flop | +0.512 ns | +0.885 ns | +1.529 ns |
| Hold, flop to flop | +0.298 ns | +0.581 ns | +1.062 ns |
| Hold, into the SRAMs | +0.301 ns | +0.634 ns | +1.241 ns |
| Hold, all paths | +0.288 ns | +0.581 ns | +1.062 ns |

¹ The reported worst setup slack is 0.000 ns at the typical and slow
corners. That path is a latch borrowing time (SRAM `A_DOUT` into a FIFO
master latch, which is transparent while the data arrives): STA reports
borrowing as zero slack, and it is not a violation.

The constraints in `chip/layout/ferisc_pnr.sdc` add to LibreLane's default SDC:

- **the SCK clock** and the input and output timing of the SPI pins seen
  from SCK;
- **no hold check into the FIFO word latches from the master latch bank
  that is opening at that edge**: the word never reads the bank of the
  same parity, so the path cannot fail (setup is still checked, and the
  simulations stop on two writes in a row to the same parity);
- **targeted hold margins during repair only**: 0.25 ns more at the SRAM
  clock pins, 0.10 ns at the FIFO master latches and 0.12 ns at the flops
  that read the FIFO words. Raising the margin of the whole design instead
  pads every short path and breaks routing; signoff STA uses the normal
  uncertainty;
- **clock tree buffers kept in place** (`FIRM`) during the two timing
  repair steps, so that legalising thousands of hold buffers does not push
  a leaf buffer hundreds of microns away from its sinks;
- a guard that shortens long delay chains on the SRAM clock branches,
  which does nothing with the current netlist.

## Power

Power at the default switching activity (OpenROAD's estimate, not a
measurement): 15.07 mW at the typical corner, of which 10.97 mW internal,
4.07 mW switching and 0.03 mW leakage.

The IR-drop report runs on the routed design: at the typical corner the
worst drop is 0.46 mV on VPWR (0.04 % of 1.2 V, average 0.05 mV) and
0.45 mV on VGND, and every power shape, including the SRAM rails `VDD!`,
`VDDARRAY!` and `VSS!`, is connected to the grid.

### Why LibreLane 3.1.0.dev4

From LibreLane 3.1.0.dev6 on, OpenROAD's power grid check reports a short
where the Metal4 stripes cross the SRAM: the SRAM's LEF has a Metal4
obstruction over the gap between its `VDD!` and `VDDARRAY!` segments, and
the check takes the obstruction for metal. The SRAM's GDS has no metal
there. Tiny Tapeout confirmed the short is a false positive and recommends
LibreLane 3.1.0.dev4 for designs that use the IHP SRAM, so that the
IR-drop report runs (the earlier versions' check does not see the
obstruction). CI pins that version (`librelane-version` in
`.github/workflows/ci.yaml`) and `RUN_IRDROP_REPORT` is on.

Two other ways were looked at and not taken: routing VPWR over the SRAMs
in TopMetal1 (the precheck forbids TopMetal1 on this PDK, it is reserved
for the chip power grid) and a copy of the SRAM LEF with the obstruction
cut at the stripes (it works, but it edits a PDK file the precheck
compares against).

## Flow settings

The settings in `src/config.json` that differ from the Tiny Tapeout
template, grouped by the problem they solve.

| Setting | Why |
| --- | --- |
| `SYNTH_STRATEGY` AREA 0 | AREA 3 synthesis gives fewer, larger cells that place in tighter clusters: with Yosys 0.71 the area above the right SRAM became unroutable. AREA 0 routed with little overflow under every LibreLane version tried, for about one point more utilisation |
| `PL_MAX_PHI_COEFFICIENT` 1.0 | a slower density ramp in global placement. The placer of LibreLane 3.1.0.dev8 left Metal3, the only horizontal routing layer, overflowing above the SRAMs (global routing overflow 2,871 against 73 with dev4) |
| `DESIGN_REPAIR_REMOVE_BUFFERS` | removes the synthesis buffers before repair. CTS used them as sub-roots in front of the FIFO clock gates and never moved them; one ended 660 µm from its gates and the word latch writes missed hold |
| `DESIGN_REPAIR_MAX_WIRE_LENGTH` 500 (and `GRT_`) | buffers nets longer than 500 µm: on one setup path a single NAND drove 1 mm of wire |
| `PL_` / `GRT_RESIZER_SETUP_SLACK_MARGIN` 1.5 / 0.75 | hold repair reuses the setup margin; at 0 it buffered paths that became setup critical once routed |
| `GRT_ADJUSTMENT` 0.15 | global routing keeps 15 % of each tile's routing capacity in reserve instead of 30 %. With 30 %, the last global routing (after hold repair, with no timing repair after it) sent short nets on long detours to stay out of the reserve: under LibreLane 3.1.0 one net of 1,373 µm joined cells 175 µm apart and 14 paths from an SRAM missed setup by up to 0.376 ns. 0.20 still left such detours on the split RTL (a 581 µm route between cells 104 µm apart, 2 to 7 slew violations depending on the module order); 0.15 leaves none, and 0.10 leaves one short that detailed routing cannot fix |
| `PL_OPTIMIZE_MIRRORING` false | the mirroring pass that runs inside each timing repair flipped, or not, one cell from run to run under 3.1.0.dev4, so the same Verilog gave one of two layouts. Without it two runs give the same layout |
| `MAX_SLEW_VIOLATION_CORNERS`, `MAX_CAP_VIOLATION_CORNERS` `["*"]` | LibreLane only warns about slew and capacitance violations by default, so a layout with slew violations passed; now the flow fails on them |
| `DRT_ANTENNA_REPAIR_ITERS` 10 | detailed routing repairs antennas for up to 10 rounds instead of 3. Under 3.1.0.dev4 the loop stops as soon as none is left; under 3.1.0 it runs all 10 (about 14 minutes more) and the final layout is the same. Under 3.1.0.dev4 the timing repair after global routing gives one of two layouts from run to run (one hold cell mirrored); one of them ended the 3 default rounds with one net at ratio 216 for a limit of 200 |
| `PL_` / `GRT_RESIZER_HOLD_SLACK_MARGIN` 0.15 / 0.5 | hold margin for the gap between estimated and routed wires. Runs at 0.55 and above added so many hold buffers that routing failed |
| `MACROS` instances | the four SRAMs along the bottom edge, 472 µm (7 power stripe pitches) apart, so that detailed routing does not have to cross them |
| `PDN_MACRO_CONNECTIONS`, `meta.substituting_steps` | the SRAMs' two supply pairs, and the SRAM power stripe step of the Tiny Tapeout example in place of the default power grid step |
| `RSZ_DONT_TOUCH_RX` | keeps repair away from the FIFO write enable delay and the bank select, whose timing the RTL sets |
| `ERROR_ON_PDN_VIOLATIONS`, `ERROR_ON_ILLEGAL_OVERLAPS` false | the SRAM obstruction false short described above; KLayout DRC and LVS stay fatal |
| `RUN_MAGIC_DRC` false | KLayout DRC runs the PDK deck in its place; Magic was run apart on the same layout, and all its markers lie inside the SRAM macros ([Magic DRC](#magic-drc)) |

## Magic DRC

Magic's DRC is off in the flow: it is single-threaded, takes over an hour
on this design, and reads the SRAM macros with the rules of ordinary
logic. The competition allows that as long as every marker is inside a
macro, so it was run apart on the GDS of the reference build: **123,743
markers, all of them inside the four SRAM macros, 0 outside** (the second
layout LibreLane 3.1.0.dev4 can give: 123,743; the 3.1.0 build: 123,752,
also 0 outside). KLayout's
DRC, with the PDK's own deck, reports 0 errors on the same GDS.

The kinds of markers on that layout:

| Magic rule | Markers |
| --- | --- |
| Metal2 minimum area (M2.d) | 61,440 |
| "Can't overlap those layers" | 58,905 |
| "Can't abut or partially overlap between subcells" | 1,472 |
| Extension of the tie diffusion (LU.d, LU.d1) | 1,320 |
| N-diffusion to N-well spacing, SRAM exception (NW.d) | 460 |
| Contact in SRAM (Cnt.c, SRAM exception) | 98 |
| N-diffusion contact (Cnt.c) | 48 |

## Building the layout

### As CI does

The `gds` job of `.github/workflows/ci.yaml` runs
[tt-gds-action](https://github.com/TinyTapeout/tt-gds-action) at the
`ttihp27a` tag with `librelane-version: 3.1.0.dev4`. The action installs
that LibreLane with pip, the PDK version Tiny Tapeout pins for the
shuttle, and tt-support-tools, then runs
`tt_tool.py --create-user-config` and `tt_tool.py --harden` (LibreLane in
its Docker image). The job runs on a pushed tag and on a manual run, with
the `precheck` and `gl_test` jobs after it. The PDK version
the build used is in `tt_submission/pdk.json` of its artifact.

To reproduce it outside CI, on a machine with Docker:

```sh
python -m venv venv && . venv/bin/activate
pip install librelane==3.1.0.dev4 ciel==3.3.0
git clone https://github.com/TinyTapeout/tt-support-tools tt
pip install -r tt/requirements.txt
make tt-sources                       # chip/sv/ferisc.sv from the Spade sources
ciel enable --pdk ihp-sg13cmos5l <PDK_VERSION>
./tt/tt_tool.py --create-user-config --pdk ihp-sg13cmos5l
./tt/tt_tool.py --harden --pdk ihp-sg13cmos5l
```

with `<PDK_VERSION>` taken from the `pdk.json` of a CI build.

### With the Nix shell

`nix develop` (the default shell of `flake.nix`) supplies LibreLane and
its tools without Docker, and `make gds` runs LibreLane directly into
`runs/<tag>/`:

```sh
git clone https://github.com/TinyTapeout/tt-support-tools tt
pip install ciel==3.3.0
PDK_ROOT="$PWD/pdk" ciel enable --pdk ihp-sg13cmos5l <PDK_VERSION>
make gds                              # RUN_TAG=name to choose the run name
make gds-check RUN_DIR=runs/<tag>     # precheck and gate-level cocotb
make gl-lockstep NETLIST=runs/<tag>/final/nl/tt_um_marcantoinem_ferisc.nl.v
```

The flake still pins LibreLane **3.1.0.dev8**, not the dev4 CI uses: with
it the power grid check reports the SRAM false short described above, so
a local run needs `RUN_IRDROP_REPORT` set to false. Signoff otherwise
closes under dev8 and later (3.1.0: below).

### Under LibreLane 3.1.0

Since 23 December 2026 the `ttihp27a` action installs LibreLane 3.1.0 by
default ("must be >= 3.1.0 for ihp-sg13cmos5l"). The CI keeps dev4, with
the IR-drop report, but the same RTL and settings also sign off under
3.1.0 (same PDK, `RUN_IRDROP_REPORT` false because of the SRAM false
short), so a rebuild with the action's default gives a working chip:

| | 3.1.0 | 3.1.0.dev4 |
| --- | --- | --- |
| Global routing overflow, detailed routing violations | 0, 0 | 0, 0 |
| Setup | no violation (slow corner, outside latches: +1.42 ns) | no violation (+1.07 ns) |
| Hold, fast / typical / slow | +0.190 / +0.450 / +0.877 ns | +0.288 / +0.581 / +1.062 ns |
| Max slew / max cap | 0 / 0 | 0 / 0 |
| DRC / LVS / antenna | 0 / 0 / 0 | 0 / 0 / 0 |
| Utilisation, wire length | 63.4 %, 2.70 m | 63.9 %, 2.67 m |
| IR drop | not run (false short) | VPWR 0.46 mV |
| Magic DRC markers outside the SRAMs | 0 | 0 |
| Precheck, gate-level cocotb, lockstep (8 seeds), SDF at 3 corners, netlist = RTL | pass | pass |

With the earlier global routing reserve (30 %) the 3.1.0 build failed
setup by 0.376 ns; the thread count (4 or 24) gives the same layout to
the via.

`chip/layout/precheck.sh` runs the Tiny Tapeout precheck with KLayout's deep
mode; the precheck's default flat mode spends hours in connectivity setup
on a tile this size, without checking anything more.
