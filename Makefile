SWIM ?= swim
VIVADO ?= vivado
CARGO ?= cargo
SURFER ?= surfer

.PHONY: all build test waveform project gui bitstream hardware program tt-sources tt-test tt-lockstep gds gds-check clean
all: bitstream

build:
	$(SWIM) build

test: build
	$(CARGO) test --workspace

tt-sources: build
	cp build/spade.sv src/ferisc.sv

tt-test: tt-sources
	$(MAKE) -C test

tt-lockstep: tt-sources
	$(MAKE) -C test/lockstep

gds: tt-sources
	bash scripts/harden.sh

gds-check:
	@test -n "$(RUN_DIR)" || { echo 'Usage: make gds-check RUN_DIR=runs/<tag>' >&2; exit 1; }
	bash scripts/precheck.sh "$(RUN_DIR)"
	$(MAKE) -C test GATES=yes

waveform: test
	$(SURFER) build/ferisc.vcd

project: build
	mkdir -p build/vivado
	$(VIVADO) -mode batch -notrace -source scripts/project.tcl -log build/vivado/project.log -journal build/vivado/project.jou

gui: project
	$(VIVADO) -mode gui build/vivado/pynq_z2.xpr -log build/vivado/gui.log -journal build/vivado/gui.jou

bitstream: project
	$(VIVADO) -mode batch -notrace -source scripts/build.tcl -log build/vivado/build.log -journal build/vivado/build.jou

hardware:
	mkdir -p build/vivado
	$(VIVADO) -mode batch -notrace -source scripts/hardware.tcl -log build/vivado/hardware.log -journal build/vivado/hardware.jou

program: bitstream
	$(VIVADO) -mode batch -notrace -source scripts/hardware.tcl -log build/vivado/program.log -journal build/vivado/program.jou -tclargs program

clean:
	$(SWIM) clean
	rm -f src/ferisc.sv
