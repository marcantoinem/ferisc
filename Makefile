SWIM ?= swim
VIVADO ?= vivado
CARGO ?= cargo
SURFER ?= surfer

.PHONY: all build test waveform project gui bitstream hardware program clean
all: bitstream

build:
	$(SWIM) build

test: build
	$(CARGO) test --test integration -- --nocapture

waveform: test
	$(SURFER) build/osp_unit.vcd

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
	swim clean
