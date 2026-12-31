# Browser simulator: the real RTL through Verilator and emscripten, and the
# simulator's logic (assembler, SPI host, test bench, decoders, examples)
# through Rust (core/, wasm32-unknown-unknown).
#
#   make -C web          builds web/dist (needs verilator and em++, cargo
#                        with the wasm32-unknown-unknown target)
#   make -C web app      only the page and the Rust wasm (cargo): enough
#                        when web/dist already has chip.js and chip.wasm
#   make -C web serve    serves web/dist on http://localhost:8000
#   make -C web dev      serves app/ over dist/: page edits show on reload
#   make -C web test     unit tests, the chip and examples, the page in
#                        Chromium (see README.md, Tests)
#   make -C web unit     unit tests only (Rust and JS): no chip, no browser
#   make -C web server   the page and the build server (cargo for Rust
#                        programs) on http://127.0.0.1:8080, see README.md
#
# The RTL is ../chip/sv/ferisc.sv (make tt-sources), or chip/build/spade.sv when it is
# missing.

VERILATOR ?= verilator
EMXX ?= em++
CARGO ?= cargo
NODE ?= node

ROOT := $(abspath ..)
RTL := $(firstword $(wildcard $(ROOT)/chip/sv/ferisc.sv) $(ROOT)/chip/build/spade.sv)
SOURCES := $(ROOT)/chip/sv/spade.vlt $(RTL) $(ROOT)/chip/sv/ferisc_ram.sv $(ROOT)/chip/sv/ferisc_spi.sv sim/sim_top.sv
OBJ := build/verilated
DIST := dist
VROOT = $(shell $(VERILATOR) --getenv VERILATOR_ROOT)

EXPORTS := _sim_init,_sim_set_host,_sim_miso,_sim_half_tick,_sim_clk,_sim_set_pad,_sim_pad_wave,_sim_run,_sim_probes,_sim_trace,_sim_trace_capacity,_sim_trace_written,_sim_cycle,_malloc,_free

.PHONY: all app serve dev test unit server clean
all: $(DIST)/chip.js app
app: $(DIST)/ferisc_web.wasm $(DIST)/index.html $(DIST)/floorplan.png

$(OBJ)/Vferisc_sim_top.h: $(SOURCES)
	mkdir -p $(OBJ)
	$(VERILATOR) --cc -O3 --no-timing -Wno-fatal -Wno-UNOPTFLAT -Wno-lint \
		--top-module ferisc_sim_top --Mdir $(OBJ) $(SOURCES)

$(DIST)/chip.js: $(OBJ)/Vferisc_sim_top.h sim/sim.cpp sim/wasm_stubs.cpp
	mkdir -p $(DIST)
	$(EMXX) -O2 -std=c++20 -I$(OBJ) -I$(VROOT)/include -I$(VROOT)/include/vltstd \
		-DVL_IGNORE_UNKNOWN_ARCH \
		sim/sim.cpp sim/wasm_stubs.cpp $(OBJ)/*.cpp $(VROOT)/include/verilated.cpp $(VROOT)/include/verilated_threads.cpp \
		-sMODULARIZE=1 -sEXPORT_ES6=1 -sEXPORT_NAME=createChip -sALLOW_MEMORY_GROWTH=1 \
		-sENVIRONMENT=web,worker,node -sEXPORTED_FUNCTIONS=$(EXPORTS) \
		-sEXPORTED_RUNTIME_METHODS=HEAPU32,HEAPU8 -o $@

$(DIST)/ferisc_web.wasm: $(shell find core/src -name "*.rs") core/Cargo.toml $(shell find $(ROOT)/software -path "*/src/*.rs")
	mkdir -p $(DIST)
	cd core && $(CARGO) build --release --target wasm32-unknown-unknown
	cp core/target/wasm32-unknown-unknown/release/ferisc_web.wasm $@

$(DIST)/index.html: $(shell find app -type f)
	mkdir -p $(DIST)
	rm -rf $(DIST)/lib $(DIST)/ui
	cp -R app/. $(DIST)/

# The floorplan of the final layout (docs/images), under the die view.
$(DIST)/floorplan.png: $(ROOT)/docs/images/floorplan.png
	mkdir -p $(DIST)
	cp $< $@

serve: all
	$(NODE) serve.mjs

dev: app
	$(NODE) serve.mjs --dev

server: all
	cd server && $(CARGO) run --release -- --dist ../$(DIST)

unit:
	cd core && $(CARGO) test
	$(NODE) --test test/unit/*.test.mjs

test: all unit
	$(NODE) --test test/chip.test.mjs test/e2e.test.mjs

clean:
	rm -rf build $(DIST) core/target node_modules server/target
