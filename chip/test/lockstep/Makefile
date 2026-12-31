# Old-vs-new lockstep comparison. See tb.sv.
#
#   make                       latch memories against the flop memories (same RTL)
#   make REF=/path/ferisc.sv   current RTL against another generated ferisc.sv
#   make SEED=7 NOPS=2500      longer run with another seed
#   make gl NETLIST=x.nl.v     the routed netlist (zero delay) against the RTL
#   make gl-seeds -j8 SEEDS="1 2 3 4 5 6 7 8" NOPS=1000   many seeds at once
IVERILOG ?= iverilog
VVP ?= vvp
SRC := $(abspath ../../sv)
REF ?= $(SRC)/ferisc.sv
REF_RAM ?= $(SRC)/ferisc_ram.sv
SEED ?= 1
NOPS ?= 200
BUILD := build

.PHONY: all gl gl-seeds clean
all: $(BUILD)/lockstep.vvp
	$(VVP) -n $< +seed=$(SEED) +nops=$(NOPS) $(PLUSARGS) | tee $(BUILD)/run.log
	@grep -q 'mismatches=0 xcycles=0' $(BUILD)/run.log

# The reference is the same set of modules under other names, compiled with
# the flop memories.
$(BUILD)/ref.sv: $(REF) $(REF_RAM)
	mkdir -p $(BUILD)
	{ echo '`define FERISC_FLOP_RAM'; cat $(REF) $(wildcard $(REF_RAM)); echo; echo '`undef FERISC_FLOP_RAM'; } \
	| sed -e 's/\\ferisc::/\\ref::/g' -e 's/\\std::/\\refstd::/g' -e 's/\\core::/\\refcore::/g' \
	      -e 's/tt_um_marcantoinem_ferisc/ref_top/g' -e 's/pynq_top/ref_pynq_top/g' \
	      -e 's/clk_wiz_core/ref_clk_wiz_core/g' \
	      -e 's/ferisc_\(latch_ram\|gate_delay\|clock_and\|data_delay\|read_port\|imem\)/ref_\1/g' > $@

# The host SPI port (ferisc_spi.sv) is the same module in both builds.
$(BUILD)/lockstep.vvp: tb.sv $(BUILD)/ref.sv $(SRC)/ferisc.sv $(SRC)/ferisc_ram.sv $(SRC)/ferisc_spi.sv
	$(IVERILOG) -g2012 -s tb -o $@ $(SRC)/ferisc.sv $(SRC)/ferisc_ram.sv $(SRC)/ferisc_spi.sv $(BUILD)/ref.sv tb.sv

# Gate-level lockstep: the netlist of the hardened design (as the gl_test
# job gets it) is the DUT, the RTL in chip/sv/ the reference, with the IHP cell
# and SRAM models in zero delay. It checks that the netlist (resizing, hold
# buffers, clock tree) computes what the RTL does, cycle for cycle.
NETLIST ?= $(abspath ../gate_level_netlist.v)
PDK_ROOT ?= $(abspath ../../../pdk)
PDK_LIBS := $(PDK_ROOT)/ihp-sg13cmos5l/libs.ref
GL_MODELS := $(wildcard $(PDK_LIBS)/sg13cmos5l_stdcell/verilog/sg13cmos5l_udp.v) \
	$(PDK_LIBS)/sg13cmos5l_stdcell/verilog/sg13cmos5l_stdcell.v \
	$(PDK_LIBS)/sg13cmos5l_sram/verilog/RM_IHPSG13_1P_core_behavioral_bm_bist.v \
	$(PDK_LIBS)/sg13cmos5l_sram/verilog/RM_IHPSG13_1P_256x16_c2_bm_bist.v
SEEDS ?= 1 2 3 4

$(BUILD)/gl.vvp: tb.sv $(BUILD)/ref.sv $(SRC)/ferisc_spi.sv $(NETLIST)
	$(IVERILOG) -g2012 -DFUNCTIONAL -s tb -o $@ $(GL_MODELS) $(NETLIST) $(SRC)/ferisc_spi.sv $(BUILD)/ref.sv tb.sv

gl: $(BUILD)/gl.vvp
	$(VVP) -n $< +seed=$(SEED) +nops=$(NOPS) $(PLUSARGS) | tee $(BUILD)/gl-$(SEED).log
	@grep -q 'mismatches=0 xcycles=0' $(BUILD)/gl-$(SEED).log

gl-seeds: $(addprefix $(BUILD)/gl-seed-,$(SEEDS))
	@cat $(addsuffix .log,$(addprefix $(BUILD)/gl-,$(SEEDS))) | grep 'mismatches='

$(BUILD)/gl-seed-%: $(BUILD)/gl.vvp
	$(VVP) -n $< +seed=$* +nops=$(NOPS) $(PLUSARGS) > $(BUILD)/gl-$*.log
	@grep -q 'mismatches=0 xcycles=0' $(BUILD)/gl-$*.log || { tail -20 $(BUILD)/gl-$*.log; exit 1; }

clean:
	rm -rf $(BUILD)
