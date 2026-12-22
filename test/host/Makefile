# host/ against the RTL of the chip (src/ferisc.sv): `make host-test` from the root.
SIM ?= icarus
TOPLEVEL_LANG = verilog
TOPLEVEL = tb
COCOTB_TEST_MODULES = test_host
export PYTHONPATH := $(CURDIR):$(abspath ../../host):$(PYTHONPATH)

COMPILE_ARGS += -g2012
VERILOG_SOURCES = $(CURDIR)/tb.v $(addprefix $(abspath ../../src)/,ferisc.sv ferisc_ram.sv ferisc_spi.sv)

include $(shell cocotb-config --makefiles)/Makefile.sim
