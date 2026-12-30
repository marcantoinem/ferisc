SIM ?= icarus
TOPLEVEL_LANG = verilog
TOPLEVEL = tb
MODULE = test
COCOTB_TEST_MODULES = test
PDK_ROOT ?= $(abspath ../pdk)

VERILOG_SOURCES = $(CURDIR)/tb.v
COMPILE_ARGS += -g2012
ifeq ($(GATES),yes)
COMPILE_ARGS += -DGL_TEST
VERILOG_SOURCES += $(wildcard $(PDK_ROOT)/ihp-sg13cmos5l/libs.ref/sg13cmos5l_stdcell/verilog/sg13cmos5l_udp.v)
VERILOG_SOURCES += $(PDK_ROOT)/ihp-sg13cmos5l/libs.ref/sg13cmos5l_stdcell/verilog/sg13cmos5l_stdcell.v
VERILOG_SOURCES += $(CURDIR)/gate_level_netlist.v
# Program memory macro (behavioural model).
COMPILE_ARGS += -DFUNCTIONAL
VERILOG_SOURCES += $(PDK_ROOT)/ihp-sg13cmos5l/libs.ref/sg13cmos5l_sram/verilog/RM_IHPSG13_1P_core_behavioral_bm_bist.v
VERILOG_SOURCES += $(PDK_ROOT)/ihp-sg13cmos5l/libs.ref/sg13cmos5l_sram/verilog/RM_IHPSG13_1P_256x16_c2_bm_bist.v
SIM_BUILD = sim_build/gl
else
VERILOG_SOURCES += $(abspath ../rtl/sv/ferisc.sv)
VERILOG_SOURCES += $(abspath ../rtl/sv/ferisc_ram.sv)
VERILOG_SOURCES += $(abspath ../rtl/sv/ferisc_spi.sv)
SIM_BUILD = sim_build/rtl
endif

include $(shell cocotb-config --makefiles)/Makefile.sim
