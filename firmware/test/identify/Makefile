# Identification of an unknown bus (firmware/identify.py) on the RTL
# (chip/sv/ferisc.sv): `make identify-test` from the root, docs/identify.md.
#
# With the flip-flop version of the FIFO memories, which simulates twice as
# fast; `make tt-lockstep` checks that both behave the same.
RTL = $(addprefix ../../../chip/sv/,ferisc.sv ferisc_ram.sv ferisc_spi.sv)
SERVER = sim_build/server

.PHONY: all test server clean
all: test

server: $(SERVER)

$(SERVER): server.cpp $(RTL)
	verilator --cc --exe --build -j 0 -O3 --x-assign fast --x-initial fast --Mdir sim_build -o server \
		-Wno-fatal -Wno-lint -DFERISC_FLOP_RAM --top-module tt_um_marcantoinem_ferisc \
		-CFLAGS "-O3 -march=native" -MAKEFLAGS "OPT_FAST=-O3 OPT_SLOW=-O1 OPT_GLOBAL=-O2" \
		$(RTL) server.cpp > sim_build.log 2>&1 || { cat sim_build.log; exit 1; }

# The generators read by sigrok, then a small draw, always the same.
test: server
	python3 -m pytest -q test_buses.py
	python3 draw.py ci-0 12 4

clean:
	rm -rf sim_build sim_build.log
