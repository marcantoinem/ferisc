#!/usr/bin/env bash
# Formal equivalence of a routed netlist and the RTL (make gl-equiv): see
# README.md in this directory. Usage:
#   run.sh NETLIST LIBERTY [OUT_DIR]
# NETLIST is the final netlist of a hardening run (final/nl/*.nl.v),
# LIBERTY the CMOS5L standard cell library (any corner: only the cell
# functions are used). The RTL is ferisc.sv, ferisc_ram.sv, ferisc_spi.sv
# and sram_blackbox.v of $RTL_DIR (default: chip/sv/). Give the chip/sv/ of the
# hardening run: Spade does not number its internal nets the same way on
# every build, so a fresh ferisc.sv does not match an older netlist.
set -euo pipefail
netlist=$(realpath "$1")
liberty=$(realpath "$2")
here=$(cd "$(dirname "$0")" && pwd)
out=${3:-$here/../../build/gl_equiv}
src=$(realpath "${RTL_DIR:-$here/../../sv}")
mkdir -p "$out"
cd "$out"

cat > prep.ys <<EOF
# Gold: the RTL, with the IHP delay cells of chip/sv/ferisc_ram.sv.
read_liberty -ignore_miss_func $liberty
read_verilog -sv $src/sram_blackbox.v
logger -nowarn "Latch inferred for signal .*ferisc_latch_ram"
read_verilog -sv -DFERISC_IHP_CELLS $src/ferisc.sv $src/ferisc_ram.sv $src/ferisc_spi.sv
hierarchy -top tt_um_marcantoinem_ferisc
proc; flatten; delete t:\$scopeinfo
# The FSM extraction of synthesis (one-hot), so that both designs encode
# their two small state machines the same way.
opt_expr; opt_clean; opt -nodffe -nosdff; fsm
opt -fast; techmap; opt -fast
techmap -map $here/latches.v; dffunmap; opt -fast -nodffe -nosdff; dffunmap
splitnets; opt_clean
rename tt_um_marcantoinem_ferisc gold
write_rtlil gold.il
design -reset
# Gate: the netlist, its cells replaced by their liberty functions. Only
# the netlist's own net names stay visible (not the cells' pin names).
read_liberty -ignore_miss_func $liberty
read_verilog -sv $src/sram_blackbox.v
read_verilog $netlist
hierarchy -top tt_um_marcantoinem_ferisc
select -write top_nets.txt tt_um_marcantoinem_ferisc/w:*
flatten; delete t:\$scopeinfo
select -read top_nets.txt
select -set top %
select -clear
rename -hide w:* @top %d
opt -fast; opt_dff
techmap -map $here/latches.v; dffunmap; opt -fast -nodffe -nosdff; dffunmap
opt_clean
rename tt_um_marcantoinem_ferisc gate
write_rtlil gate.il
EOF
yosys -q -l prep.log prep.ys

python3 "$here/keypoints.py" gold.il gate.il gold_cut.il gate_cut.il keypoints.json blacklist.txt

cat > check.ys <<EOF
read_rtlil gold_cut.il
read_rtlil gate_cut.il
async2sync
opt_clean
equiv_make -blacklist blacklist.txt gold gate equiv
hierarchy -top equiv
equiv_simple
equiv_induct -undef
tee -o status.txt equiv_status
EOF
yosys -q -l check.log check.ys
python3 "$here/keypoints.py" --summary keypoints.json status.txt
