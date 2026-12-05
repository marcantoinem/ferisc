# Old-vs-new lockstep comparison. See tb.sv.
#
#   make                       latch memories against the flop memories (same RTL)
#   make REF=/path/ferisc.sv   current RTL against another generated ferisc.sv
#   make SEED=7 NOPS=2500      longer run with another seed
IVERILOG ?= iverilog
VVP ?= vvp
SRC := $(abspath ../../src)
REF ?= $(SRC)/ferisc.sv
REF_RAM ?= $(SRC)/ferisc_ram.sv
SEED ?= 1
NOPS ?= 200
BUILD := build

.PHONY: all clean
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
	      -e 's/clk_wiz_200/ref_clk_wiz_200/g' \
	      -e 's/ferisc_\(latch_ram\|gate_delay\|data_delay\|read_port\|imem\)/ref_\1/g' > $@

# The host SPI port (ferisc_spi.sv) is the same module in both builds.
$(BUILD)/lockstep.vvp: tb.sv $(BUILD)/ref.sv $(SRC)/ferisc.sv $(SRC)/ferisc_ram.sv $(SRC)/ferisc_spi.sv
	$(IVERILOG) -g2012 -s tb -o $@ $(SRC)/ferisc.sv $(SRC)/ferisc_ram.sv $(SRC)/ferisc_spi.sv $(BUILD)/ref.sv tb.sv

clean:
	rm -rf $(BUILD)
