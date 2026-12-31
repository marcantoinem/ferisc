# Gate-level simulation of the routed netlist with SDF back-annotation.
# See README.md.
#
#   make CORNER=slow RUN_DIR=runs/wokwi          one corner: SDF check, cocotb, lockstep
#   make all RUN_DIR=runs/wokwi -j3               the three corners
#   make CORNER=slow NETLIST=x.nl.v SDF=x.sdf     explicit files
#   make CORNER=slow PERIOD_PS=10000 SUFFIX=-100mhz   overspeed (must fail)
#
# Tools: iverilog/vvp 12+, python3 with cocotb (`nix develop .#sim`).
IVERILOG ?= iverilog
VVP ?= vvp
PYTHON ?= python3
CORNER ?= typ
RUN_DIR ?= $(abspath ../../../runs/wokwi)
NETLIST ?= $(RUN_DIR)/final/nl/tt_um_marcantoinem_ferisc.nl.v
CORNER_DIR_slow := nom_slow_1p08V_125C
CORNER_DIR_typ := nom_typ_1p20V_25C
CORNER_DIR_fast := nom_fast_1p32V_m40C
SDF ?= $(RUN_DIR)/final/sdf/$(CORNER_DIR_$(CORNER))/tt_um_marcantoinem_ferisc__$(CORNER_DIR_$(CORNER)).sdf
# Setup is checked with the largest delays (slow, typical), hold with the
# smallest (fast): see sdf_prep.py.
PICK_slow := max
PICK_typ := max
PICK_fast := min
PICK ?= $(PICK_$(CORNER))
PERIOD_PS ?= 16667
SEED ?= 1
NOPS ?= 200
NPROTO ?= 24
# Extra sdf_prep.py options, e.g. SCALE='--scale inst=2' (negative control)
PREP_ARGS ?=
SUFFIX ?=
B := build/$(CORNER)$(SUFFIX)

PDK_ROOT ?= $(abspath ../../../pdk)
PDK_LIBS := $(PDK_ROOT)/ihp-sg13cmos5l/libs.ref
MODEL_SRC := $(PDK_LIBS)/sg13cmos5l_stdcell/verilog/sg13cmos5l_udp.v \
	$(PDK_LIBS)/sg13cmos5l_stdcell/verilog/sg13cmos5l_stdcell.v \
	$(PDK_LIBS)/sg13cmos5l_sram/verilog/RM_IHPSG13_1P_core_behavioral_bm_bist.v \
	$(PDK_LIBS)/sg13cmos5l_sram/verilog/RM_IHPSG13_1P_256x16_c2_bm_bist.v
# The models in 1 ps precision (the PDK files say 1ns/10ps, which would
# round every SDF delay to 10 ps). Nothing else changes. No FUNCTIONAL: the
# SRAM model then has its specify block (A_CLK -> A_DOUT).
MODELS := $(addprefix build/models/,$(notdir $(MODEL_SRC)))
SRC := $(abspath ../../sv)

.PHONY: corner all prep txn cocotb clean
corner: txn cocotb
all:
	$(MAKE) CORNER=slow corner
	$(MAKE) CORNER=typ corner
	$(MAKE) CORNER=fast corner

build/models/%.v:
	mkdir -p build/models
	sed 's#`timescale 1ns/10ps#`timescale 1ns/1ps#' $(filter %/$*.v,$(MODEL_SRC)) > $@

prep: $(B)/gl.v
$(B)/gl.v: sdf_prep.py $(NETLIST) $(SDF) $(MODELS)
	mkdir -p $(B)
	md5sum $(NETLIST) $(SDF) > $(B)/inputs.md5
	$(PYTHON) sdf_prep.py --netlist $(NETLIST) --sdf $(SDF) --pick $(PICK) \
		--models $(MODELS) --out-netlist $@ --out-sdf $(B)/gl.sdf --report $(B)/prep.txt \
		--allow-missing 'RM_IHPSG13_1P_256x16_c2_bm_bist:A_BIST_CLK->A_DOUT' $(PREP_ARGS)

# vvp says this at each change of an SRAM output: the A_CLK -> A_DOUT path
# is one 16-bit path in the model, so it takes one delay for all bits.
# sdf_prep.py gives it the fastest bit and adds the rest per bit.
FILTER = grep -v -e '^sorry: multi-bit module path delays' -e 'using the LSB delay for all bits'
# Any SDF ERROR or WARNING from vvp means an entry was not applied.
CHECK_SDF = ! grep -E 'SDF (ERROR|WARNING)' $(1) || { echo 'SDF annotation incomplete' >&2; exit 1; }

../lockstep/build/ref.sv:
	$(MAKE) -C ../lockstep build/ref.sv

$(B)/txn.vvp: tb_txn.sv $(B)/gl.v ../lockstep/build/ref.sv $(SRC)/ferisc_spi.sv
	$(IVERILOG) -g2012 -gspecify -DSDF_ANNOTATE -s tb -o $@ $(MODELS) $(B)/gl.v \
		$(SRC)/ferisc_spi.sv ../lockstep/build/ref.sv tb_txn.sv 2> $(B)/iverilog.log || { cat $(B)/iverilog.log; exit 1; }

txn: $(B)/txn.vvp
	cd $(B) && t0=$$(date +%s) && $(VVP) -n txn.vvp +sdf=gl.sdf +seed=$(SEED) +nops=$(NOPS) \
		+nproto=$(NPROTO) +period_ps=$(PERIOD_PS) $(PLUSARGS) 2>&1 | $(FILTER) > txn.log; \
		echo "wall $$(( $$(date +%s) - t0 )) s" >> txn.log; tail -n 5 txn.log
	@$(call CHECK_SDF,$(B)/txn.log)
	@grep -q '^TXN_PASS' $(B)/txn.log

# The cocotb tests of chip/test/test.py on the annotated netlist.
cocotb: $(B)/gl.v
	$(MAKE) -f $(shell cocotb-config --makefiles)/Makefile.sim SIM=icarus TOPLEVEL_LANG=verilog \
		TOPLEVEL=tb COCOTB_TEST_MODULES=test PYTHONPATH=$(abspath ..) \
		VERILOG_SOURCES="$(abspath $(MODELS)) $(abspath $(B)/gl.v) $(abspath tb_sdf.v)" \
		COMPILE_ARGS="-g2012 -gspecify" PLUSARGS="+sdf=$(abspath $(B)/gl.sdf)" \
		SIM_BUILD=$(abspath $(B))/sim_build COCOTB_RESULTS_FILE=$(abspath $(B))/results.xml \
		FERISC_CLK_PS=$(PERIOD_PS) > $(B)/cocotb.log 2>&1 || { tail -n 30 $(B)/cocotb.log; exit 1; }
	@grep -E 'TESTS=|PASS|FAIL' $(B)/cocotb.log | tail -n 5
	@$(call CHECK_SDF,$(B)/cocotb.log)
	@! grep -q 'failure' $(B)/results.xml

clean:
	rm -rf build
