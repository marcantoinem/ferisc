# Every target of the repository. The rules are in the Makefile of each project.
CHIP := build test formal formal-programs waveform project gui bitstream hardware program \
	tt-sources rtl-check tt-test tt-lockstep gl-lockstep gl-sdf gl-equiv replay gds gds-check clean

.PHONY: all host-test identify-test web web-test $(CHIP)
all: bitstream

# Paths given on the command line are relative to this folder.
override NETLIST := $(abspath $(NETLIST))
override LIBERTY := $(abspath $(LIBERTY))
override RTL_DIR := $(abspath $(RTL_DIR))
override RUN_DIR := $(abspath $(RUN_DIR))
PATHS = $(foreach path,NETLIST LIBERTY RTL_DIR RUN_DIR,$(if $($(path)),$(path)="$($(path))"))

$(CHIP):
	$(MAKE) -C chip $@ $(PATHS)

# The MicroPython host of the demo board (firmware/) against the RTL.
host-test: tt-sources
	$(MAKE) -C firmware/test

# An unknown bus identified by firmware/identify.py on the RTL, on a few random
# buses (firmware/test/identify/README.md, docs/identify.md).
identify-test: tt-sources
	$(MAKE) -C firmware/test/identify

# Browser simulator of the real RTL: web/dist (see web/README.md).
web: tt-sources
	$(MAKE) -C web

web-test: tt-sources
	$(MAKE) -C web test
