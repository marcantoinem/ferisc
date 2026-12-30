SWIM ?= swim
VIVADO ?= vivado
CARGO ?= cargo
SURFER ?= surfer

.PHONY: all build test host-test identify-test formal formal-programs waveform project gui bitstream hardware program tt-sources tt-test tt-lockstep gl-lockstep gl-sdf gl-equiv replay gds gds-check web web-test clean
all: bitstream

# One thread for the Spade compiler: it numbers the modules it generates in the
# order its threads ask for them, so with several threads every build of the
# same sources gives another ferisc.sv, and another layout. With one the file
# is the same byte for byte on one machine, for about 0.05 s more. It still
# depends on the order the file system lists rtl/spade/*.spade in, so another
# machine can number the modules differently (the same logic, another
# layout): rtl/sv/ferisc.sv is committed, as hardened, and the CI hardens that
# file. `make tt-sources` rewrites it; `make rtl-check` says whether the
# committed file is the one this machine builds.
build:
	RAYON_NUM_THREADS=1 $(SWIM) build

test: build
	$(CARGO) test --workspace

tt-sources: build
	cp build/spade.sv rtl/sv/ferisc.sv

.PHONY: rtl-check
rtl-check: build
	@if cmp -s build/spade.sv rtl/sv/ferisc.sv; then echo "rtl/sv/ferisc.sv is what this machine builds"; \
	else echo "rtl/sv/ferisc.sv differs from this machine's build (module numbering can differ between machines; compare with make gl-equiv or a Yosys equivalence before hardening it)"; fi

tt-test: tt-sources
	$(MAKE) -C test

# The MicroPython host of the demo board (host/) against the RTL.
host-test: tt-sources
	$(MAKE) -C test/host

# An unknown bus identified by host/identify.py on the RTL, on a few random
# buses (test/identify/README.md, docs/identify.md).
identify-test: tt-sources
	$(MAKE) -C test/identify

tt-lockstep: tt-sources
	$(MAKE) -C test/lockstep

# The routed netlist against the RTL: NETLIST=path/to/final/nl/....nl.v
gl-lockstep:
	$(MAKE) -C test/lockstep gl-seeds

# The routed netlist with the SDF delays of the slow, typical and fast
# corners: cocotb tests and transaction-level lockstep against the RTL
# (test/sdf/README.md). RUN_DIR=runs/<tag> (its final/nl and final/sdf).
gl-sdf: tt-sources
	$(MAKE) -C test/sdf all RUN_DIR=$(abspath $(or $(RUN_DIR),runs/wokwi))

# The routed netlist against the RTL, formally (scripts/gl_equiv/README.md):
# NETLIST=.../final/nl/....nl.v LIBERTY=.../sg13cmos5l_stdcell_typ_1p20V_25C.lib
# [RTL_DIR=the rtl/sv/ of the hardening run (ferisc.sv as hardened)]
gl-equiv:
	@test -n "$(NETLIST)" -a -n "$(LIBERTY)" || { echo 'Usage: make gl-equiv NETLIST=... LIBERTY=... [RTL_DIR=run/rtl/sv]' >&2; exit 1; }
	RTL_DIR="$(RTL_DIR)" bash scripts/gl_equiv/run.sh "$(NETLIST)" "$(LIBERTY)"

# Every claim of the documentation, replayed with one line of result each
# (scripts/replay.sh; run in `nix develop .#sim`). Optional: BLIND_SEED,
# BLIND_ROUNDS, NETLIST + LIBERTY [+ RTL_DIR] for gl-equiv, RUN_DIR for gl-sdf.
replay:
	BLIND_SEED="$(BLIND_SEED)" BLIND_ROUNDS="$(BLIND_ROUNDS)" NETLIST="$(NETLIST)" LIBERTY="$(LIBERTY)" RTL_DIR="$(RTL_DIR)" RUN_DIR="$(RUN_DIR)" bash scripts/replay.sh

# Formal proofs of the FIFO (flop and latch RAM), the CRC, the clock divider and the bit helpers: formal/README.md
# (Spade numbers the FIFO module after its generics: formal/fifo_held.vh
# names it for formal/fifo.sv.)
formal: tt-sources
	grep -o 'module \\ferisc::fifo::fifo_held\[[0-9]*\]' rtl/sv/ferisc.sv | head -n 1 \
		| sed 's/^module /`define FIFO_HELD /' > formal/fifo_held.vh
	cd formal && for proof in bits clkdiv coder coder_rx core crc deadline fifo fifo_latch host hostlink imem isa slot spare spi_front timing top; do sby -f $$proof.sby || exit 1; done

# The timing of each library program proved on the generated RTL (formal/program.sv),
# in parallel (JOBS=n), and the check that a wrong walk fails: formal/README.md
formal-programs: tt-sources
	bash scripts/prove_programs.sh
	bash scripts/mutate_programs.sh

gds: tt-sources
	bash scripts/harden.sh

gds-check:
	@test -n "$(RUN_DIR)" || { echo 'Usage: make gds-check RUN_DIR=runs/<tag>' >&2; exit 1; }
	bash scripts/precheck.sh "$(RUN_DIR)"
	$(MAKE) -C test GATES=yes

# Browser simulator of the real RTL: web/dist (see web/README.md).
web: tt-sources
	$(MAKE) -C web

web-test: tt-sources
	$(MAKE) -C web test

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
